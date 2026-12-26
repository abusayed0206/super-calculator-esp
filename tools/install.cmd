@rem Installs the calculators on the board, which must be connected by USB and switched on.
@cd /d "%~dp0"
@pack.exe && espflash.exe write-bin --chip esp32p4 --baud 921600 0x0 handheld.bin && echo Ready.
@pause
