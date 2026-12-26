/* QEMU plugin: estimates the time that the caches and memories of the ESP32-P4 add.
 *
 * The delays are not Espressif's. They were measured on real boards by others; docs/simulation.md
 * names the sources. Assumed: 400 MHz, one core, no prefetch, one instruction in 1.2 clock ticks.
 *
 * Arguments: data=<first address after code and constants>
 */
#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <glib.h>
#include <qemu-plugin.h>

QEMU_PLUGIN_EXPORT int qemu_plugin_version = QEMU_PLUGIN_VERSION;

#define LINE 6
#define MARKS 0x81FF0000u
/* Code, constants, variables and the stack; above are the ROM and the heap, which are in PSRAM. */
#define INTERNAL_END 0x81000000u
#define WINDOW 63

/* Clock ticks. */
enum { L2_HIT = 13, PSRAM = 224, WRITE_BACK = 160, FLASH_SLOW = 2800, FLASH_FAST = 740 };

typedef struct {
    int sets, ways;
    uint32_t *tags; /* line number << 1 | changed, newest first; 0 is empty */
} Cache;

static Cache make(int bytes, int ways)
{
    Cache c = { bytes / 64 / ways, ways, NULL };
    c.tags = calloc((size_t)c.sets * ways, sizeof *c.tags);
    return c;
}

/* Returns whether the line was there. *out is the changed line that had to leave, or 0. */
static inline bool touch(Cache *c, uint32_t line, bool write, uint32_t *out)
{
    uint32_t *t = c->tags + (size_t)(line & (c->sets - 1)) * c->ways;
    int i = 0;
    *out = 0;
    while (i < c->ways && t[i] >> 1 != line) {
        i++;
    }
    bool hit = i < c->ways;
    uint32_t mine = hit ? t[i] | write : line << 1 | write;
    if (!hit) {
        i = c->ways - 1;
        *out = t[i] & 1 ? t[i] >> 1 : 0;
    }
    memmove(t + 1, t, i * sizeof *t);
    t[0] = mine;
    return hit;
}

typedef struct {
    const char *name;
    Cache l2;
    int code; /* ticks to fetch a line of code or constants */
    double time, last, recent[WINDOW], second;
    uint64_t code_misses, data_misses;
} Setup;

static Setup setups[4];
static Cache l1i, l1d;
static uint32_t data_start;
static uint64_t instructions;
static int at, parts;

typedef struct {
    uint32_t count, lines, first;
} Block;

static void l2(uint32_t line, bool write, bool code)
{
    for (int i = 0; i < 4; i++) {
        Setup *s = &setups[i];
        uint32_t out;
        s->time += L2_HIT;
        if (!touch(&s->l2, line, write, &out)) {
            s->time += code ? s->code : PSRAM;
            *(code ? &s->code_misses : &s->data_misses) += 1;
        }
        if (out) {
            s->time += WRITE_BACK;
        }
    }
}

static void on_block(unsigned int cpu, void *data)
{
    Block *b = data;
    uint32_t out;
    instructions += b->count;
    for (int i = 0; i < 4; i++) {
        setups[i].time += b->count * 1.2;
    }
    for (uint32_t line = b->first; line < b->first + b->lines; line++) {
        if (!touch(&l1i, line, false, &out)) {
            l2(line, false, true);
        }
    }
}

static void mark(uint32_t kind)
{
    for (int i = 0; i < 4; i++) {
        Setup *s = &setups[i];
        if (kind == 1) {
            double sum = 0;
            s->recent[at] = s->time - s->last;
            for (int k = 0; k < WINDOW; k++) {
                sum += s->recent[k];
            }
            s->second = sum > s->second ? sum : s->second;
        } else if (kind == 2) {
            char text[160];
            snprintf(text, sizeof text, "memory %d %s %.0f %" PRIu64 " %" PRIu64 "\n", parts, s->name,
                     s->second, s->code_misses, s->data_misses);
            qemu_plugin_outs(text);
            memset(s->recent, 0, sizeof s->recent);
            s->second = 0;
            s->code_misses = s->data_misses = 0;
        }
        s->last = s->time;
    }
    at = kind == 1 ? (at + 1) % WINDOW : at;
    parts += kind == 2;
}

static void on_memory(unsigned int cpu, qemu_plugin_meminfo_t info, uint64_t vaddr, void *data)
{
    uint32_t a = vaddr, out;
    bool write = qemu_plugin_mem_is_store(info);
    if (a - MARKS < 12) {
        mark((a - MARKS) / 4);
        return;
    }
    if (a < 0x80000000u) {
        return;
    }
    if (touch(&l1d, a >> LINE, write, &out)) {
        return;
    }
    if (a >= data_start && a < INTERNAL_END) {
        for (int i = 0; i < 4; i++) {
            setups[i].time += L2_HIT;
        }
    } else {
        l2(a >> LINE, write, a < data_start);
    }
    if (out >= INTERNAL_END >> LINE) {
        for (int i = 0; i < 4; i++) {
            uint32_t gone;
            if (!touch(&setups[i].l2, out, true, &gone) || gone) {
                setups[i].time += WRITE_BACK;
            }
        }
    }
}

static void on_translate(qemu_plugin_id_t id, struct qemu_plugin_tb *tb)
{
    size_t n = qemu_plugin_tb_n_insns(tb);
    Block *b = malloc(sizeof *b); /* kept, because the code may run until the end */
    uint32_t first = qemu_plugin_tb_vaddr(tb);
    struct qemu_plugin_insn *last = qemu_plugin_tb_get_insn(tb, n - 1);
    b->count = n;
    b->first = first >> LINE;
    b->lines = (qemu_plugin_insn_vaddr(last) >> LINE) - b->first + 1;
    qemu_plugin_register_vcpu_tb_exec_cb(tb, on_block, QEMU_PLUGIN_CB_NO_REGS, b);
    for (size_t i = 0; i < n; i++) {
        qemu_plugin_register_vcpu_mem_cb(qemu_plugin_tb_get_insn(tb, i), on_memory, QEMU_PLUGIN_CB_NO_REGS,
                                         QEMU_PLUGIN_MEM_RW, NULL);
    }
}

QEMU_PLUGIN_EXPORT int qemu_plugin_install(qemu_plugin_id_t id, const qemu_info_t *info, int argc,
                                           char **argv)
{
    if (argc != 1 || strncmp(argv[0], "data=", 5)) {
        return -1;
    }
    data_start = strtoul(argv[0] + 5, NULL, 0);
    l1i = make(16 << 10, 4);
    l1d = make(64 << 10, 2);
    setups[0] = (Setup){ .name = "flash-as-built", .l2 = make(256 << 10, 8), .code = FLASH_SLOW };
    setups[1] = (Setup){ .name = "flash-fast", .l2 = make(256 << 10, 8), .code = FLASH_FAST };
    setups[2] = (Setup){ .name = "psram-256K", .l2 = make(256 << 10, 8), .code = PSRAM };
    setups[3] = (Setup){ .name = "psram-512K", .l2 = make(512 << 10, 8), .code = PSRAM };
    qemu_plugin_register_vcpu_tb_trans_cb(id, on_translate);
    return 0;
}
