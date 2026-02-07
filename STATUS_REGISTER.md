# Status Register Bitfield Description

Based on Enedis-MOP-CPT_002E (Section 6.2.3.14).
The status register represents the meter's operating state at the time of frame transmission.
It is transmitted as 8 ASCII characters (Hexadecimal '0'-'9', 'A'-'F'), with the most significant byte first.

| Affected Function | Status / Meaning | Associated Bit in Status Register |
| :--- | :--- | :--- |
| **Dry Contact** | 0 = Closed<br>1 = Open | Bit 0 |
| **Breaking Device** | 0 = Closed<br>1 = Open due to over-power<br>2 = Open due to over-voltage<br>3 = Open due to load shedding<br>4 = Open on PLC or Euridis command<br>5 = Open due to over-heating with current > max switching current<br>6 = Open due to over-heating with current < max switching current | Bits 1 (LSB) to 3 (MSB) |
| **Distributor Terminal Cover State** | 0 = Closed<br>1 = Open | Bit 4 |
| **Unused** | Always 0 | Bit 5 |
| **Over-voltage on a Phase** | 0 = No over-voltage<br>1 = Over-voltage | Bit 6 |
| **Reference Power Exceeded** | 0 = No excess<br>1 = Excess in progress | Bit 7 |
| **Producer/Consumer Operation** | 0 = Consumer<br>1 = Producer | Bit 8 |
| **Active Energy Direction** | 0 = Positive active energy<br>1 = Negative active energy | Bit 9 |
| **Current Tariff on Supply Contract** | 0 = Energy allocated to Index 1<br>1 = Energy allocated to Index 2<br>2 = Energy allocated to Index 3<br>3 = Energy allocated to Index 4<br>4 = Energy allocated to Index 5<br>5 = Energy allocated to Index 6<br>6 = Energy allocated to Index 7<br>7 = Energy allocated to Index 8<br>8 = Energy allocated to Index 9<br>9 = Energy allocated to Index 10 | Bits 10 (LSB) to 13 (MSB) |
| **Current Tariff on Distributor Contract** | 0 = Energy allocated to Index 1<br>1 = Energy allocated to Index 2<br>2 = Energy allocated to Index 3<br>3 = Energy allocated to Index 4 | Bits 14 (LSB) and 15 (MSB) |
| **Clock Degraded Mode**<br>*(Loss of internal clock timestamp)* | 0 = Correct clock<br>1 = Clock in degraded mode | Bit 16 |
| **Tele-information Output State** | 0 = Historic mode<br>1 = Standard mode | Bit 17 |
| **Unused** | Not used | Bit 18 |
| **Euridis Communication Output State** | 00 = Disabled<br>01 = Enabled without security<br>11 = Enabled with security<br>*(Binary notation)* | Bits 19 (LSB) and 20 (MSB) |
| **PLC Status** | 00 = New/Unlock<br>01 = New/Lock<br>10 = Registered<br>*(Binary notation)* | Bits 21 (LSB) and 22 (MSB) |
| **PLC Synchronization** | 0 = Meter not synchronized<br>1 = Meter synchronized | Bit 23 |
| **Day Color for Historic Tempo Contract** | 0 = No announcement<br>1 = Blue<br>2 = White<br>3 = Red | Bits 24 (LSB) and 25 (MSB) |
| **Tomorrow's Color for Historic Tempo Contract** | 0 = No announcement<br>1 = Blue<br>2 = White<br>3 = Red | Bits 26 (LSB) and 27 (MSB) |
| **Mobile Peak Notice** | 0 = No notice in progress<br>1 = PM1 notice in progress<br>2 = PM2 notice in progress<br>3 = PM3 notice in progress<br>*(Tempo and EJP contracts included)* | Bits 28 (LSB) to 29 (MSB) |
| **Mobile Peak (PM)** | 0 = No mobile peak<br>1 = PM 1 in progress<br>2 = PM 2 in progress<br>3 = PM 3 in progress<br>*(Tempo and EJP contracts included)* | Bits 30 (LSB) to 31 (MSB) |
