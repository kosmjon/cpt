# Character Codes for Display, Disk and Print

## Display

192 C0  Reverse Video "RV"
This code preceeds the title line of each page in secondary storage. On screen entire line is displayed in reverse video (white on black.)
192 C1  Horizontal bypass "HBYP"
Compound code indicating the number of char positions to skip before starting to display the line.
194 C2  Primary jump "JUMP"
195 C3  Secondary jump "JUMP2"
196 C4  Character underline "UL"
placed in front of each char on the screen and in secondary storage indicating this char is to be underlined. It is then translated into "ULB" and "ULE" sequences by the printer driver for printer usage.
197 C5  - 
198 C6  Begin underline "ULB"
Begin underline - all char following are underlined. Not recommended for secondary storage.
199 C7  End underline "ULE"
Underline in progress shall end at this point. Not recommended for secondary storage.
200 C8  Reverse display "RD"
201 C9  Select font "SFONT1"
202 CA  Select font "SFONT"
Alternate font code - This char is placed before each alt font char (Scientific Symbols on standard systems, Standard chars on Arabic and Hebrew systems.)
203 CB  Font select "FONT"
204 CC  -
205 CD  -   
206 CE  - 
207 CF  -
