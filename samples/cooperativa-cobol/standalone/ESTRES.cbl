       IDENTIFICATION DIVISION.
       PROGRAM-ID. ESTRES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  M01  PIC S9(15)V99 VALUE -575.10.
       01  M02  PIC S9(15)V99 VALUE 951006262.51.
       01  M03  PIC S9(15)V99 VALUE 518131.23.
       01  M04  PIC S9(15)V99 VALUE 390121.36.
       01  M05  PIC S9(15)V99 VALUE 754.84.
       01  M06  PIC S9(15)V99 VALUE 360.96.
       01  M07  PIC S9(15)V99 VALUE 387178080950387.54.
       01  M08  PIC S9(15)V99 VALUE 869728.43.
       01  M09  PIC S9(15)V99 VALUE 517350.58.
       01  M10  PIC S9(15)V99 VALUE 966452544267.40.
       01  M11  PIC S9(15)V99 VALUE 888.24.
       01  M12  PIC S9(15)V99 VALUE -433.60.
       01  T01  PIC 9V9(6) VALUE 1.286771.
       01  T02  PIC 9V9(6) VALUE 6.404539.
       01  T03  PIC 9V9(6) VALUE 9.094032.
       01  T04  PIC 9V9(6) VALUE 2.286108.
       01  T05  PIC 9V9(6) VALUE 9.075795.
       01  T06  PIC 9V9(6) VALUE 1.842008.
       01  R2   PIC S9(15)V99 VALUE ZERO.
       01  R4   PIC S9(13)V9(4) VALUE ZERO.
       01  RU   PIC 9(15)V99 VALUE ZERO.
       01  RS   PIC S9(5)V99 VALUE ZERO.
       01  RC   PIC 9(3)V99 VALUE ZERO.
       01  RI   PIC S9(7) VALUE ZERO.
       01  RK   PIC 9(3) VALUE ZERO.
       PROCEDURE DIVISION.
           COMPUTE RI =
               M04 * T06 * 1.5
           DISPLAY "L001 " RI
           COMPUTE RC =
               M01 - M01
           DISPLAY "L002 " RC
           COMPUTE RI ROUNDED =
               (M08 + M07) / 11 * 1.07
           DISPLAY "L003 " RI
           COMPUTE R2 ROUNDED =
               (25 + M03) / 1.5 * 0.9
               ON SIZE ERROR DISPLAY "L004 SE " R2
               NOT ON SIZE ERROR DISPLAY "L004 OK " R2
           END-COMPUTE
           COMPUTE R2 ROUNDED =
               M05 * 0.035 * T03
           DISPLAY "L005 " R2
           COMPUTE RC =
               M08 * 0.9
           DISPLAY "L006 " RC
           COMPUTE RU ROUNDED =
               7 / 360 * 3
           DISPLAY "L007 " RU
           COMPUTE R4 =
               M07 / 11 / 0.9
           DISPLAY "L008 " R4
           COMPUTE R4 ROUNDED =
               (M02 + M09) / 360 * 0.9
           DISPLAY "L009 " R4
           COMPUTE RC =
               M10 * 12 + M06
           DISPLAY "L010 " RC
           COMPUTE R4 =
               M08 - 1000
           DISPLAY "L011 " R4
           COMPUTE R4 =
               M04 / 12 / 11
           DISPLAY "L012 " R4
           COMPUTE R4 =
               M07 - M09
           DISPLAY "L013 " R4
           COMPUTE R2 =
               0 - 7 / 7
           DISPLAY "L014 " R2
           COMPUTE RC =
               M04 / 11 / 360
           DISPLAY "L015 " RC
           COMPUTE RK ROUNDED =
               25 * T01 + M10
           DISPLAY "L016 " RK
           COMPUTE RS ROUNDED =
               (M11 + M03) / 11 * 1.5
               ON SIZE ERROR DISPLAY "L017 SE " RS
               NOT ON SIZE ERROR DISPLAY "L017 OK " RS
           END-COMPUTE
           COMPUTE RK ROUNDED =
               M03 / T06 / 12
           DISPLAY "L018 " RK
           COMPUTE RI ROUNDED =
               (25 + M01) / 1.5 * T04
           DISPLAY "L019 " RI
           COMPUTE R2 ROUNDED =
               M09 - M10
           DISPLAY "L020 " R2
           COMPUTE RS ROUNDED =
               0 - M06 / 7
               ON SIZE ERROR DISPLAY "L021 SE " RS
               NOT ON SIZE ERROR DISPLAY "L021 OK " RS
           END-COMPUTE
           COMPUTE R2 ROUNDED =
               0 - M09 / 3
           DISPLAY "L022 " R2
           COMPUTE RC =
               (M05 + M05) / 0.9 * T05
           DISPLAY "L023 " RC
           COMPUTE RS ROUNDED =
               M01 * T05 * T03
           DISPLAY "L024 " RS
           COMPUTE R2 =
               M01 * T02 * T02
           DISPLAY "L025 " R2
           COMPUTE RI ROUNDED =
               M01 / T01 / 1.5
           DISPLAY "L026 " RI
           COMPUTE RK =
               0 - M03 / 12
           DISPLAY "L027 " RK
           COMPUTE RC =
               M02 * 12 * 0.035
           DISPLAY "L028 " RC
           COMPUTE RK =
               360 * 12 + M08
           DISPLAY "L029 " RK
           COMPUTE R2 =
               M09 - M12
           DISPLAY "L030 " R2
           COMPUTE RC ROUNDED =
               1000 * T01 * T05
           DISPLAY "L031 " RC
           COMPUTE RK ROUNDED =
               M09 * 1.5 + M07
           DISPLAY "L032 " RK
           COMPUTE R2 =
               7 - 12
           DISPLAY "L033 " R2
           COMPUTE RS ROUNDED =
               M06 / 3 / 0.9
           DISPLAY "L034 " RS
           COMPUTE RS =
               360 / 0.9 * 3
           DISPLAY "L035 " RS
           COMPUTE RI ROUNDED =
               M01 * 12 * T06
           DISPLAY "L036 " RI
           COMPUTE RU ROUNDED =
               M04 - M05
           DISPLAY "L037 " RU
           COMPUTE R2 ROUNDED =
               M02 * T06 + M02
           DISPLAY "L038 " R2
           COMPUTE R4 =
               M06 * T04 * T03
               ON SIZE ERROR DISPLAY "L039 SE " R4
               NOT ON SIZE ERROR DISPLAY "L039 OK " R4
           END-COMPUTE
           COMPUTE RS ROUNDED =
               0 - M06 / 11
               ON SIZE ERROR DISPLAY "L040 SE " RS
               NOT ON SIZE ERROR DISPLAY "L040 OK " RS
           END-COMPUTE
           COMPUTE RU =
               M03 * T04 * T01
           DISPLAY "L041 " RU
           COMPUTE R2 ROUNDED =
               360 * T01 + M03
               ON SIZE ERROR DISPLAY "L042 SE " R2
               NOT ON SIZE ERROR DISPLAY "L042 OK " R2
           END-COMPUTE
           COMPUTE RC =
               M06 / 7 * 3
           DISPLAY "L043 " RC
           COMPUTE RS =
               25 * 1.07 + 12
           DISPLAY "L044 " RS
           COMPUTE RU ROUNDED =
               M04 * 0.9
           DISPLAY "L045 " RU
           COMPUTE RK =
               M11 - M08
               ON SIZE ERROR DISPLAY "L046 SE " RK
               NOT ON SIZE ERROR DISPLAY "L046 OK " RK
           END-COMPUTE
           COMPUTE RI =
               M06 / 7 / 360
               ON SIZE ERROR DISPLAY "L047 SE " RI
               NOT ON SIZE ERROR DISPLAY "L047 OK " RI
           END-COMPUTE
           COMPUTE RI ROUNDED =
               (M10 + M07) / 360 * 12
           DISPLAY "L048 " RI
           COMPUTE RI ROUNDED =
               0 - 7 / 7
               ON SIZE ERROR DISPLAY "L049 SE " RI
               NOT ON SIZE ERROR DISPLAY "L049 OK " RI
           END-COMPUTE
           COMPUTE RI =
               M06 - M11
               ON SIZE ERROR DISPLAY "L050 SE " RI
               NOT ON SIZE ERROR DISPLAY "L050 OK " RI
           END-COMPUTE
           COMPUTE R4 =
               M10 * T03 + 360
           DISPLAY "L051 " R4
           COMPUTE RS ROUNDED =
               (M04 + M10) / 0.9 * T02
           DISPLAY "L052 " RS
           COMPUTE RU ROUNDED =
               M02 / 11 * 3
           DISPLAY "L053 " RU
           COMPUTE RK ROUNDED =
               M07 - M05
           DISPLAY "L054 " RK
           COMPUTE RK ROUNDED =
               M07 * T03 * T05
               ON SIZE ERROR DISPLAY "L055 SE " RK
               NOT ON SIZE ERROR DISPLAY "L055 OK " RK
           END-COMPUTE
           COMPUTE RC ROUNDED =
               M02 * T06 + M01
           DISPLAY "L056 " RC
           COMPUTE RU ROUNDED =
               (360 + M07) / 11 * 0.9
           DISPLAY "L057 " RU
           COMPUTE R4 ROUNDED =
               M02 * T01 * T06
           DISPLAY "L058 " R4
           COMPUTE RK =
               (M07 + M04) / 3 * 0.9
           DISPLAY "L059 " RK
           COMPUTE RK ROUNDED =
               M03 / 12 * 3
               ON SIZE ERROR DISPLAY "L060 SE " RK
               NOT ON SIZE ERROR DISPLAY "L060 OK " RK
           END-COMPUTE
           COMPUTE R2 =
               M03 * T01 + M08
           DISPLAY "L061 " R2
           COMPUTE RC ROUNDED =
               25 * 0.9 + M01
           DISPLAY "L062 " RC
           COMPUTE RI ROUNDED =
               0 - M12 / 0.9
           DISPLAY "L063 " RI
           COMPUTE R4 =
               360 * T05 * T01
           DISPLAY "L064 " R4
           COMPUTE RU =
               M06 / 360 / 360
           DISPLAY "L065 " RU
           COMPUTE R2 ROUNDED =
               (M09 + M01) / 12 * T04
               ON SIZE ERROR DISPLAY "L066 SE " R2
               NOT ON SIZE ERROR DISPLAY "L066 OK " R2
           END-COMPUTE
           COMPUTE RC ROUNDED =
               M01 * 0.035 * T02
           DISPLAY "L067 " RC
           COMPUTE RS ROUNDED =
               (M06 + M05) / 1.5 * T05
           DISPLAY "L068 " RS
           COMPUTE R2 ROUNDED =
               (M11 + M07) / 0.9 * T04
               ON SIZE ERROR DISPLAY "L069 SE " R2
               NOT ON SIZE ERROR DISPLAY "L069 OK " R2
           END-COMPUTE
           COMPUTE RC ROUNDED =
               M09 - 12
           DISPLAY "L070 " RC
           COMPUTE RS =
               12 - 25
           DISPLAY "L071 " RS
           COMPUTE R4 =
               M10 * T06 * T03
               ON SIZE ERROR DISPLAY "L072 SE " R4
               NOT ON SIZE ERROR DISPLAY "L072 OK " R4
           END-COMPUTE
           COMPUTE R2 =
               7 / 12 * 3
           DISPLAY "L073 " R2
           COMPUTE R2 =
               M06 * T06 * 12
           DISPLAY "L074 " R2
           COMPUTE RK ROUNDED =
               360 - 360
           DISPLAY "L075 " RK
           COMPUTE R2 ROUNDED =
               (M12 + 25) / T05 * 0.9
               ON SIZE ERROR DISPLAY "L076 SE " R2
               NOT ON SIZE ERROR DISPLAY "L076 OK " R2
           END-COMPUTE
           COMPUTE R4 ROUNDED =
               25 * T04
           DISPLAY "L077 " R4
           COMPUTE RU ROUNDED =
               0 - M11 / 0.9
           DISPLAY "L078 " RU
           COMPUTE RU ROUNDED =
               M09 * T01
           DISPLAY "L079 " RU
           COMPUTE RU ROUNDED =
               360 * 0.9 + M05
           DISPLAY "L080 " RU
           COMPUTE RK ROUNDED =
               M05 * T06 + M03
           DISPLAY "L081 " RK
           COMPUTE RU =
               M03 * T06
           DISPLAY "L082 " RU
           COMPUTE RC ROUNDED =
               M03 * 1.5 * T03
           DISPLAY "L083 " RC
           COMPUTE RI =
               12 / 0.9 * 3
           DISPLAY "L084 " RI
           COMPUTE RI =
               M07 * T06 + M12
           DISPLAY "L085 " RI
           COMPUTE RK ROUNDED =
               M10 * T05
               ON SIZE ERROR DISPLAY "L086 SE " RK
               NOT ON SIZE ERROR DISPLAY "L086 OK " RK
           END-COMPUTE
           COMPUTE R4 =
               3 / 7 / 360
           DISPLAY "L087 " R4
           COMPUTE RS =
               M03 * 1.5 + 25
           DISPLAY "L088 " RS
           COMPUTE R2 =
               M04 * T03 * T03
           DISPLAY "L089 " R2
           COMPUTE RU =
               12 * 0.035 + M12
           DISPLAY "L090 " RU
           COMPUTE RC ROUNDED =
               0 - M06 / 1.5
           DISPLAY "L091 " RC
           COMPUTE RC =
               3 * 0.035 + M09
           DISPLAY "L092 " RC
           COMPUTE RI =
               0 - 3 / 12
               ON SIZE ERROR DISPLAY "L093 SE " RI
               NOT ON SIZE ERROR DISPLAY "L093 OK " RI
           END-COMPUTE
           COMPUTE RU ROUNDED =
               1000 * T03 * T06
           DISPLAY "L094 " RU
           COMPUTE R4 ROUNDED =
               M09 * 0.035 * T02
           DISPLAY "L095 " R4
           COMPUTE RS ROUNDED =
               M09 - M05
           DISPLAY "L096 " RS
           COMPUTE RI =
               (3 + M07) / 3 * 12
           DISPLAY "L097 " RI
           COMPUTE RS ROUNDED =
               M02 * T01
           DISPLAY "L098 " RS
           COMPUTE RK =
               M11 * T01 * T06
           DISPLAY "L099 " RK
           COMPUTE R4 ROUNDED =
               M11 * 0.035
           DISPLAY "L100 " R4
           COMPUTE RS ROUNDED =
               M04 / 12 * 3
               ON SIZE ERROR DISPLAY "L101 SE " RS
               NOT ON SIZE ERROR DISPLAY "L101 OK " RS
           END-COMPUTE
           COMPUTE RS =
               (M07 + 7) / 12 * 1.07
           DISPLAY "L102 " RS
           COMPUTE RK ROUNDED =
               M01 * T01
           DISPLAY "L103 " RK
           COMPUTE RI ROUNDED =
               M10 * 1.5 * T03
           DISPLAY "L104 " RI
           COMPUTE RC ROUNDED =
               M10 / 7 / T01
               ON SIZE ERROR DISPLAY "L105 SE " RC
               NOT ON SIZE ERROR DISPLAY "L105 OK " RC
           END-COMPUTE
           COMPUTE RC ROUNDED =
               360 * T05 * 1.5
           DISPLAY "L106 " RC
           COMPUTE R4 ROUNDED =
               M01 - M01
           DISPLAY "L107 " R4
           COMPUTE RC ROUNDED =
               M04 * 0.035
               ON SIZE ERROR DISPLAY "L108 SE " RC
               NOT ON SIZE ERROR DISPLAY "L108 OK " RC
           END-COMPUTE
           COMPUTE RS =
               M09 / 11 / 3
           DISPLAY "L109 " RS
           COMPUTE RI =
               (M06 + M10) / 11 * T04
           DISPLAY "L110 " RI
           COMPUTE RU =
               M07 * 0.035 + M10
           DISPLAY "L111 " RU
           COMPUTE R2 ROUNDED =
               M12 * T01 + M08
               ON SIZE ERROR DISPLAY "L112 SE " R2
               NOT ON SIZE ERROR DISPLAY "L112 OK " R2
           END-COMPUTE
           COMPUTE RI ROUNDED =
               M05 / 7 * 3
           DISPLAY "L113 " RI
           COMPUTE RI =
               M07 - M10
           DISPLAY "L114 " RI
           COMPUTE R2 ROUNDED =
               M07 * T04 + M04
           DISPLAY "L115 " R2
           COMPUTE RU =
               M08 / 11 * 3
           DISPLAY "L116 " RU
           COMPUTE RI ROUNDED =
               12 * 12
           DISPLAY "L117 " RI
           COMPUTE RC ROUNDED =
               M02 * T03 * T05
           DISPLAY "L118 " RC
           COMPUTE RS =
               M11 * 1.5 * 1.07
           DISPLAY "L119 " RS
           COMPUTE RC =
               M02 - M12
           DISPLAY "L120 " RC
           COMPUTE R2 =
               M10 / 12 / 7
           DISPLAY "L121 " R2
           COMPUTE RC =
               (M11 + 3) / T04 * T03
           DISPLAY "L122 " RC
           COMPUTE RK =
               25 * T03
           DISPLAY "L123 " RK
           COMPUTE R4 ROUNDED =
               M07 * T03 + M12
           DISPLAY "L124 " R4
           COMPUTE R2 =
               7 * T02
           DISPLAY "L125 " R2
           COMPUTE RC =
               1000 * 12
           DISPLAY "L126 " RC
           COMPUTE RS =
               360 * T06 + M09
           DISPLAY "L127 " RS
           COMPUTE RC =
               M01 * T02 * T01
           DISPLAY "L128 " RC
           COMPUTE RI =
               M10 - 7
           DISPLAY "L129 " RI
           COMPUTE R2 =
               0 - M08 / 12
               ON SIZE ERROR DISPLAY "L130 SE " R2
               NOT ON SIZE ERROR DISPLAY "L130 OK " R2
           END-COMPUTE
           COMPUTE RK =
               M02 * T04 * T04
               ON SIZE ERROR DISPLAY "L131 SE " RK
               NOT ON SIZE ERROR DISPLAY "L131 OK " RK
           END-COMPUTE
           COMPUTE RK =
               M09 * 0.9 + 360
           DISPLAY "L132 " RK
           COMPUTE RS ROUNDED =
               M07 * T02 + M06
               ON SIZE ERROR DISPLAY "L133 SE " RS
               NOT ON SIZE ERROR DISPLAY "L133 OK " RS
           END-COMPUTE
           COMPUTE R2 =
               M04 * T02 + M05
           DISPLAY "L134 " R2
           COMPUTE RI ROUNDED =
               M01 * T01 + 360
           DISPLAY "L135 " RI
           COMPUTE R2 =
               0 - M10 / 360
           DISPLAY "L136 " R2
           COMPUTE RS ROUNDED =
               M08 / 360 / 11
           DISPLAY "L137 " RS
           COMPUTE RS ROUNDED =
               M03 - M06
           DISPLAY "L138 " RS
           COMPUTE RI ROUNDED =
               360 / 7 * 3
           DISPLAY "L139 " RI
           COMPUTE RU =
               0 - M04 / 1.5
           DISPLAY "L140 " RU
           COMPUTE R2 ROUNDED =
               (M12 + M09) / 7 * T02
           DISPLAY "L141 " R2
           COMPUTE R4 ROUNDED =
               M09 * T04 + M05
           DISPLAY "L142 " R4
           COMPUTE R4 =
               12 * T01 + M05
               ON SIZE ERROR DISPLAY "L143 SE " R4
               NOT ON SIZE ERROR DISPLAY "L143 OK " R4
           END-COMPUTE
           COMPUTE RS ROUNDED =
               M11 * 1.07
           DISPLAY "L144 " RS
           COMPUTE RK ROUNDED =
               0 - M08 / 12
           DISPLAY "L145 " RK
           COMPUTE RI ROUNDED =
               M09 / 1.5 * 3
           DISPLAY "L146 " RI
           COMPUTE RI =
               (M03 + M03) / 0.9 * T02
           DISPLAY "L147 " RI
           COMPUTE R4 ROUNDED =
               (3 + 3) / 12 * T05
           DISPLAY "L148 " R4
           COMPUTE RC =
               M01 * T03 * T06
           DISPLAY "L149 " RC
           COMPUTE RK =
               360 * T02 + M02
           DISPLAY "L150 " RK
           COMPUTE RU ROUNDED =
               7 * T05
           DISPLAY "L151 " RU
           COMPUTE R4 =
               M06 / 1.5 / 11
           DISPLAY "L152 " R4
           COMPUTE R2 ROUNDED =
               M06 / 0.9 * 3
           DISPLAY "L153 " R2
           COMPUTE R4 =
               M03 * T03 + M02
               ON SIZE ERROR DISPLAY "L154 SE " R4
               NOT ON SIZE ERROR DISPLAY "L154 OK " R4
           END-COMPUTE
           COMPUTE R4 =
               3 - M05
           DISPLAY "L155 " R4
           COMPUTE R4 =
               (M02 + M05) / 3 * T02
           DISPLAY "L156 " R4
           COMPUTE RK ROUNDED =
               0 - M01 / 11
               ON SIZE ERROR DISPLAY "L157 SE " RK
               NOT ON SIZE ERROR DISPLAY "L157 OK " RK
           END-COMPUTE
           COMPUTE R4 ROUNDED =
               7 * 1.5
           DISPLAY "L158 " R4
           COMPUTE RK =
               M09 - 3
           DISPLAY "L159 " RK
           COMPUTE RI =
               0 - M02 / 7
           DISPLAY "L160 " RI
           COMPUTE R4 ROUNDED =
               M06 / 11 / 12
           DISPLAY "L161 " R4
           COMPUTE RU ROUNDED =
               M08 * T03 + M09
           DISPLAY "L162 " RU
           COMPUTE RC ROUNDED =
               M06 / 12 / 0.9
           DISPLAY "L163 " RC
           COMPUTE R4 =
               M05 * T06 * T02
           DISPLAY "L164 " R4
           COMPUTE RC ROUNDED =
               M11 * T03
           DISPLAY "L165 " RC
           COMPUTE RC ROUNDED =
               M06 * T06
           DISPLAY "L166 " RC
           COMPUTE RI =
               0 - M10 / 3
           DISPLAY "L167 " RI
           COMPUTE R2 ROUNDED =
               (M05 + M10) / 1.5 * T01
           DISPLAY "L168 " R2
           COMPUTE RU ROUNDED =
               12 * T03
           DISPLAY "L169 " RU
           COMPUTE RC =
               3 * T04
           DISPLAY "L170 " RC
           COMPUTE R2 ROUNDED =
               (7 + M07) / 12 * T04
           DISPLAY "L171 " R2
           COMPUTE R2 ROUNDED =
               M06 / 360 / 11
           DISPLAY "L172 " R2
           COMPUTE RK =
               0 - M03 / 12
               ON SIZE ERROR DISPLAY "L173 SE " RK
               NOT ON SIZE ERROR DISPLAY "L173 OK " RK
           END-COMPUTE
           COMPUTE RI =
               1000 * 0.035
           DISPLAY "L174 " RI
           COMPUTE RS =
               3 * T02 * T01
           DISPLAY "L175 " RS
           COMPUTE RK ROUNDED =
               M03 * 0.9 + 12
           DISPLAY "L176 " RK
           COMPUTE RC ROUNDED =
               (M10 + M09) / T06 * T05
           DISPLAY "L177 " RC
           COMPUTE RK =
               M10 * T04
           DISPLAY "L178 " RK
           COMPUTE R4 =
               M12 * T06 * T01
           DISPLAY "L179 " R4
           COMPUTE RC =
               1000 * T06 * T04
               ON SIZE ERROR DISPLAY "L180 SE " RC
               NOT ON SIZE ERROR DISPLAY "L180 OK " RC
           END-COMPUTE
           COMPUTE R2 =
               25 * 0.035
           DISPLAY "L181 " R2
           COMPUTE R4 ROUNDED =
               M12 / 1.5 * 3
           DISPLAY "L182 " R4
           COMPUTE R4 =
               M03 / 3 / 3
           DISPLAY "L183 " R4
           COMPUTE RS =
               0 - M04 / 3
           DISPLAY "L184 " RS
           COMPUTE RI =
               M06 / 3 / 7
           DISPLAY "L185 " RI
           COMPUTE RS =
               M08 * T05 * T04
           DISPLAY "L186 " RS
           COMPUTE R4 =
               M07 / 1.5 / 0.9
           DISPLAY "L187 " R4
           COMPUTE RI ROUNDED =
               M10 * T01 * T06
           DISPLAY "L188 " RI
           COMPUTE RU =
               M04 * T01 * 0.9
           DISPLAY "L189 " RU
           COMPUTE R2 ROUNDED =
               M04 * T02 * 1.5
           DISPLAY "L190 " R2
           COMPUTE RU =
               M11 * T01 + 7
           DISPLAY "L191 " RU
           COMPUTE R4 =
               25 * 12
               ON SIZE ERROR DISPLAY "L192 SE " R4
               NOT ON SIZE ERROR DISPLAY "L192 OK " R4
           END-COMPUTE
           COMPUTE RU =
               M03 * T02 + M10
           DISPLAY "L193 " RU
           COMPUTE R2 =
               M06 * T04
           DISPLAY "L194 " R2
           COMPUTE RC =
               1000 / T03 * 3
           DISPLAY "L195 " RC
           COMPUTE RK ROUNDED =
               M02 / 0.9 / 0.9
           DISPLAY "L196 " RK
           COMPUTE RC =
               M10 * T05
           DISPLAY "L197 " RC
           COMPUTE RU =
               M02 * T04 * 1.5
           DISPLAY "L198 " RU
           COMPUTE RI =
               M12 / 11 / 1.5
           DISPLAY "L199 " RI
           COMPUTE RK ROUNDED =
               M09 / 360 / T05
           DISPLAY "L200 " RK
           COMPUTE RU ROUNDED =
               M03 * T05
           DISPLAY "L201 " RU
           COMPUTE RC ROUNDED =
               M01 - M11
           DISPLAY "L202 " RC
           COMPUTE R4 =
               M07 - M05
           DISPLAY "L203 " R4
           COMPUTE RU =
               M04 / 360 * 3
               ON SIZE ERROR DISPLAY "L204 SE " RU
               NOT ON SIZE ERROR DISPLAY "L204 OK " RU
           END-COMPUTE
           COMPUTE RU ROUNDED =
               (M12 + M01) / 1.5 * T01
           DISPLAY "L205 " RU
           COMPUTE R4 ROUNDED =
               (M09 + 1000) / 1.5 * T02
           DISPLAY "L206 " R4
           COMPUTE RK ROUNDED =
               (12 + M09) / 0.9 * T03
           DISPLAY "L207 " RK
           COMPUTE RC =
               (M04 + M03) / 1.5 * 12
               ON SIZE ERROR DISPLAY "L208 SE " RC
               NOT ON SIZE ERROR DISPLAY "L208 OK " RC
           END-COMPUTE
           COMPUTE R4 =
               M03 - M07
           DISPLAY "L209 " R4
           COMPUTE RU ROUNDED =
               (7 + M07) / 3 * T04
           DISPLAY "L210 " RU
           COMPUTE RI =
               0 - M08 / 3
           DISPLAY "L211 " RI
           COMPUTE R4 =
               0 - M09 / 12
               ON SIZE ERROR DISPLAY "L212 SE " R4
               NOT ON SIZE ERROR DISPLAY "L212 OK " R4
           END-COMPUTE
           COMPUTE R2 ROUNDED =
               M02 * T01
           DISPLAY "L213 " R2
           COMPUTE RC =
               7 * T03
           DISPLAY "L214 " RC
           COMPUTE RI ROUNDED =
               M09 / 7 / T06
               ON SIZE ERROR DISPLAY "L215 SE " RI
               NOT ON SIZE ERROR DISPLAY "L215 OK " RI
           END-COMPUTE
           COMPUTE R2 ROUNDED =
               0 - M09 / 11
           DISPLAY "L216 " R2
           COMPUTE R2 ROUNDED =
               M01 / 3 * 3
               ON SIZE ERROR DISPLAY "L217 SE " R2
               NOT ON SIZE ERROR DISPLAY "L217 OK " R2
           END-COMPUTE
           COMPUTE RK =
               (M10 + M01) / 3 * T04
           DISPLAY "L218 " RK
           COMPUTE RU =
               M12 * T01
           DISPLAY "L219 " RU
           COMPUTE RK ROUNDED =
               (M12 + M04) / T06 * T06
           DISPLAY "L220 " RK
           COMPUTE R4 =
               M01 * T03
           DISPLAY "L221 " R4
           COMPUTE RU ROUNDED =
               3 - M05
           DISPLAY "L222 " RU
           COMPUTE RC ROUNDED =
               M10 * 1.5 + 3
           DISPLAY "L223 " RC
           COMPUTE R2 =
               (M10 + M09) / 1.5 * 0.035
           DISPLAY "L224 " R2
           COMPUTE RS =
               0 - M06 / 1.5
               ON SIZE ERROR DISPLAY "L225 SE " RS
               NOT ON SIZE ERROR DISPLAY "L225 OK " RS
           END-COMPUTE
           COMPUTE RU ROUNDED =
               0 - M08 / 360
               ON SIZE ERROR DISPLAY "L226 SE " RU
               NOT ON SIZE ERROR DISPLAY "L226 OK " RU
           END-COMPUTE
           COMPUTE R4 ROUNDED =
               12 * 0.035
               ON SIZE ERROR DISPLAY "L227 SE " R4
               NOT ON SIZE ERROR DISPLAY "L227 OK " R4
           END-COMPUTE
           COMPUTE RU ROUNDED =
               M11 / 11 * 3
               ON SIZE ERROR DISPLAY "L228 SE " RU
               NOT ON SIZE ERROR DISPLAY "L228 OK " RU
           END-COMPUTE
           COMPUTE RK ROUNDED =
               (360 + M12) / 0.9 * T02
           DISPLAY "L229 " RK
           COMPUTE RK =
               (M04 + 1000) / T02 * T03
           DISPLAY "L230 " RK
           COMPUTE RK =
               360 - M11
               ON SIZE ERROR DISPLAY "L231 SE " RK
               NOT ON SIZE ERROR DISPLAY "L231 OK " RK
           END-COMPUTE
           COMPUTE RK ROUNDED =
               1000 - M03
           DISPLAY "L232 " RK
           COMPUTE RI =
               M09 * 1.5
           DISPLAY "L233 " RI
           COMPUTE RI =
               M04 / 360 / 1.5
           DISPLAY "L234 " RI
           COMPUTE R4 ROUNDED =
               360 / 0.9 * 3
           DISPLAY "L235 " R4
           COMPUTE R2 =
               (M06 + M09) / 0.9 * T06
           DISPLAY "L236 " R2
           COMPUTE RK ROUNDED =
               12 * 12 * T06
           DISPLAY "L237 " RK
           COMPUTE R4 =
               (M05 + M07) / 11 * 12
           DISPLAY "L238 " R4
           COMPUTE R2 ROUNDED =
               M04 - M06
           DISPLAY "L239 " R2
           COMPUTE RK =
               M08 * T01
           DISPLAY "L240 " RK
           SUBTRACT M09 FROM M01 GIVING RC
           DISPLAY "L241 " RC
           DIVIDE M12 BY 7 GIVING R4 ROUNDED
           DISPLAY "L242 " R4
           DIVIDE M12 BY 360 GIVING R4
           DISPLAY "L243 " R4
           ADD M12 M03 GIVING R2 ROUNDED
           DISPLAY "L244 " R2
           DIVIDE M10 BY 11 GIVING R2
           DISPLAY "L245 " R2
           DIVIDE M09 BY 11 GIVING RI ROUNDED
           DISPLAY "L246 " RI
           DIVIDE M05 BY 12 GIVING RU
           DISPLAY "L247 " RU
           MULTIPLY M01 BY 1.5 GIVING RS ROUNDED
           DISPLAY "L248 " RS
           SUBTRACT M05 FROM M03 GIVING RC
           DISPLAY "L249 " RC
           MULTIPLY M01 BY 0.035 GIVING RI ROUNDED
           DISPLAY "L250 " RI
           ADD M07 M06 GIVING RK
           DISPLAY "L251 " RK
           SUBTRACT M08 FROM M10 GIVING R4
           DISPLAY "L252 " R4
           ADD M03 M11 GIVING RI ROUNDED
           DISPLAY "L253 " RI
           SUBTRACT M11 FROM M05 GIVING RK
           DISPLAY "L254 " RK
           MULTIPLY M06 BY T06 GIVING RC ROUNDED
           DISPLAY "L255 " RC
           DIVIDE M03 BY 7 GIVING RK
           DISPLAY "L256 " RK
           DIVIDE M11 BY 11 GIVING RC ROUNDED
           DISPLAY "L257 " RC
           MULTIPLY M01 BY T06 GIVING RI ROUNDED
           DISPLAY "L258 " RI
           SUBTRACT M05 FROM M05 GIVING RU ROUNDED
           DISPLAY "L259 " RU
           DIVIDE M01 BY 12 GIVING RC
           DISPLAY "L260 " RC
           MULTIPLY M05 BY T01 GIVING RI
           DISPLAY "L261 " RI
           SUBTRACT M10 FROM M01 GIVING RC ROUNDED
           DISPLAY "L262 " RC
           ADD M08 M04 GIVING RC ROUNDED
           DISPLAY "L263 " RC
           SUBTRACT M12 FROM M04 GIVING RU ROUNDED
           DISPLAY "L264 " RU
           ADD M12 M11 GIVING RI
           DISPLAY "L265 " RI
           ADD M06 M03 GIVING RC ROUNDED
           DISPLAY "L266 " RC
           ADD M06 M10 GIVING RU ROUNDED
           DISPLAY "L267 " RU
           ADD M12 M06 GIVING R2 ROUNDED
           DISPLAY "L268 " R2
           SUBTRACT M08 FROM M11 GIVING R2 ROUNDED
           DISPLAY "L269 " R2
           ADD M06 M04 GIVING RS ROUNDED
           DISPLAY "L270 " RS
           MULTIPLY M03 BY T05 GIVING RC
           DISPLAY "L271 " RC
           DIVIDE M04 BY 360 GIVING RS
           DISPLAY "L272 " RS
           SUBTRACT M07 FROM M11 GIVING R2
           DISPLAY "L273 " R2
           MULTIPLY M12 BY 0.9 GIVING RC ROUNDED
           DISPLAY "L274 " RC
           MULTIPLY M06 BY 1.07 GIVING RS
           DISPLAY "L275 " RS
           SUBTRACT M07 FROM M08 GIVING RI ROUNDED
           DISPLAY "L276 " RI
           SUBTRACT M09 FROM M11 GIVING RK
           DISPLAY "L277 " RK
           SUBTRACT M12 FROM M10 GIVING R4 ROUNDED
           DISPLAY "L278 " R4
           DIVIDE M03 BY 360 GIVING RK ROUNDED
           DISPLAY "L279 " RK
           ADD M09 M08 GIVING R2
           DISPLAY "L280 " R2
           DIVIDE M01 BY 360 GIVING RU ROUNDED
           DISPLAY "L281 " RU
           SUBTRACT M02 FROM M05 GIVING RI
           DISPLAY "L282 " RI
           DIVIDE M05 BY 3 GIVING RK ROUNDED
           DISPLAY "L283 " RK
           DIVIDE M09 BY 11 GIVING RI ROUNDED
           DISPLAY "L284 " RI
           ADD M10 M08 GIVING RK ROUNDED
           DISPLAY "L285 " RK
           ADD M10 M08 GIVING R4 ROUNDED
           DISPLAY "L286 " R4
           MULTIPLY M05 BY T03 GIVING RK
           DISPLAY "L287 " RK
           ADD M04 M12 GIVING R2 ROUNDED
           DISPLAY "L288 " R2
           DIVIDE M09 BY 1.5 GIVING RK
           DISPLAY "L289 " RK
           SUBTRACT M01 FROM M07 GIVING RK ROUNDED
           DISPLAY "L290 " RK
           MULTIPLY M02 BY T01 GIVING RK
           DISPLAY "L291 " RK
           MULTIPLY M09 BY 1.5 GIVING R4
           DISPLAY "L292 " R4
           ADD M11 M02 GIVING RC ROUNDED
           DISPLAY "L293 " RC
           MULTIPLY M03 BY T04 GIVING RU ROUNDED
           DISPLAY "L294 " RU
           DIVIDE M07 BY T04 GIVING R4
           DISPLAY "L295 " R4
           ADD M02 M03 GIVING RK ROUNDED
           DISPLAY "L296 " RK
           DIVIDE M02 BY T01 GIVING RU ROUNDED
           DISPLAY "L297 " RU
           DIVIDE M07 BY T01 GIVING R4
           DISPLAY "L298 " R4
           DIVIDE M09 BY T01 GIVING R4
           DISPLAY "L299 " R4
           ADD M12 M05 GIVING RI
           DISPLAY "L300 " RI
           STOP RUN.
