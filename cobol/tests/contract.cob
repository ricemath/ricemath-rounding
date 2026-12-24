      *> Given input the C library rejects, when COBOL calls a function,
      *> then the caller gets a status, the output stays unchanged and
      *> the process goes on. Also: the text writers, size queries and the
      *> float32 shim agree with direct calls of the C header.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONTRACT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMDETAIL.
       01  ST                         BINARY-LONG SIGNED.
       01  CASE-NO                    BINARY-LONG UNSIGNED VALUE 0.
       01  X64                        COMP-2.
       01  OUT64                      COMP-2.
       01  ZERO64                     COMP-2 VALUE 0.
       01  X32                        COMP-1.
       01  STEP32                     COMP-1.
       01  OUT32                      COMP-1.
       01  WANT32                     COMP-1.
       01  WS-SAME                    BINARY-LONG SIGNED.
       01  INT-OUT                    BINARY-DOUBLE SIGNED.
       01  INT-A                      BINARY-DOUBLE SIGNED.
       01  INT-B                      BINARY-DOUBLE SIGNED.
       01  NULL-PTR                   USAGE POINTER VALUE NULL.
       01  TEXT-A                     PIC X(64).
       01  TEXT-B                     PIC X(64).
       01  CAP                        BINARY-C-LONG UNSIGNED.
       01  NEEDED                     BINARY-C-LONG UNSIGNED.
       01  NEEDED-B                   BINARY-C-LONG UNSIGNED.
       01  DECS                       BINARY-LONG UNSIGNED.
       01  FIGS                       BINARY-LONG UNSIGNED.
       01  MODE-N                     BINARY-LONG SIGNED.
       01  DEC-N                      BINARY-LONG SIGNED.
       01  TEXT-1                     PIC X(8) VALUE "2.675".
       01  TEXT-2                     PIC X(8) VALUE "nan".
       01  TEXT-3                     PIC X(8) VALUE "0.1".
       PROCEDURE DIVISION.
       MAIN.
      *> Bad mode.
           CALL "rm_cob_parse_f64" USING TEXT-1 X64
           MOVE 7 TO OUT64
           CALL "rm_rounding_round_decimals" USING
               BY VALUE X64 BY VALUE 2 BY VALUE 99 BY VALUE RM-EXACT
               BY REFERENCE OUT64 BY REFERENCE RM-DETAIL
               RETURNING ST
           PERFORM EXPECT-INPUT-ERROR
           IF OUT64 NOT = 7 PERFORM FAIL END-IF
      *> Bad reading.
           CALL "rm_rounding_round_decimals" USING
               BY VALUE X64 BY VALUE 2 BY VALUE RM-HALF-UP BY VALUE 5
               BY REFERENCE OUT64 BY REFERENCE RM-DETAIL
               RETURNING ST
           PERFORM EXPECT-INPUT-ERROR
      *> Not a finite number.
           CALL "rm_cob_parse_f64" USING TEXT-2 X64
           CALL "rm_rounding_round_decimals" USING
               BY VALUE X64 BY VALUE 2 BY VALUE RM-HALF-UP
               BY VALUE RM-EXACT
               BY REFERENCE OUT64 BY REFERENCE RM-DETAIL
               RETURNING ST
           PERFORM EXPECT-INPUT-ERROR
      *> Step zero.
           CALL "rm_cob_parse_f64" USING TEXT-3 X64
           MOVE 0 TO STEP32
           CALL "rm_rounding_round_to_multiple" USING
               BY VALUE X64 BY VALUE ZERO64 BY VALUE RM-HALF-UP
               BY VALUE RM-EXACT
               BY REFERENCE OUT64 BY REFERENCE RM-DETAIL
               RETURNING ST
           PERFORM EXPECT-INPUT-ERROR
      *> Figures zero.
           CALL "rm_rounding_round_significant" USING
               BY VALUE X64 BY VALUE 0 BY VALUE RM-HALF-UP
               BY VALUE RM-EXACT
               BY REFERENCE OUT64 BY REFERENCE RM-DETAIL
               RETURNING ST
           PERFORM EXPECT-INPUT-ERROR
      *> Division by zero and overflow.
           MOVE 5 TO INT-A
           MOVE 0 TO INT-B
           MOVE 9 TO INT-OUT
           CALL "rm_rounding_divide_rounded" USING
               BY VALUE INT-A BY VALUE INT-B BY VALUE RM-HALF-EVEN
               BY REFERENCE INT-OUT BY REFERENCE RM-DETAIL
               RETURNING ST
           PERFORM EXPECT-INPUT-ERROR
           IF INT-OUT NOT = 9 PERFORM FAIL END-IF
           COMPUTE INT-A = -9223372036854775807 - 1
           MOVE -1 TO INT-B
           CALL "rm_rounding_divide_rounded" USING
               BY VALUE INT-A BY VALUE INT-B BY VALUE RM-HALF-EVEN
               BY REFERENCE INT-OUT BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           IF ST NOT = RM-OVERFLOW OR RM-DETAIL-KIND NOT = RM-OVERFLOW
               PERFORM FAIL
           END-IF
      *> Null output pointer.
           CALL "rm_rounding_round_decimals" USING
               BY VALUE X64 BY VALUE 2 BY VALUE RM-HALF-UP
               BY VALUE RM-EXACT
               BY VALUE NULL-PTR BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           IF ST NOT = RM-NULL-POINTER PERFORM FAIL END-IF
      *> Text buffer too short: status 2, text and needed unchanged.
           CALL "rm_cob_parse_f64" USING TEXT-1 X64
           MOVE ALL "?" TO TEXT-A
           MOVE 99 TO NEEDED
           MOVE 2 TO CAP
           MOVE 2 TO DECS
           CALL "rm_rounding_write_fixed" USING
               BY VALUE X64 BY VALUE DECS BY VALUE RM-HALF-UP
               BY VALUE RM-SHORTEST BY REFERENCE TEXT-A
               BY VALUE CAP BY REFERENCE NEEDED
               BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           IF ST NOT = RM-LENGTH-ERROR OR NEEDED NOT = 99
               OR TEXT-A NOT = ALL "?"
               PERFORM FAIL
           END-IF
      *> Size query: null buffer, capacity 0. Then the real write.
           MOVE 0 TO CAP
           MOVE 0 TO NEEDED
           CALL "rm_rounding_write_fixed" USING
               BY VALUE X64 BY VALUE DECS BY VALUE RM-HALF-UP
               BY VALUE RM-SHORTEST BY VALUE NULL-PTR
               BY VALUE CAP BY REFERENCE NEEDED
               BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           IF ST NOT = RM-SUCCESS OR NEEDED NOT = 4 PERFORM FAIL END-IF
           MOVE 64 TO CAP
           CALL "rm_rounding_write_fixed" USING
               BY VALUE X64 BY VALUE DECS BY VALUE RM-HALF-UP
               BY VALUE RM-SHORTEST BY REFERENCE TEXT-A
               BY VALUE CAP BY REFERENCE NEEDED
               BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           IF ST NOT = RM-SUCCESS OR NEEDED NOT = 4
               OR TEXT-A (1:4) NOT = "2.68"
               PERFORM FAIL
           END-IF
      *> The float32 shim agrees with a direct call of the header.
           CALL "rm_cob_parse_f32" USING TEXT-1 X32
           MOVE 1 TO MODE-N
           PERFORM VARYING DEC-N FROM 0 BY 1 UNTIL DEC-N > 4
               PERFORM F32-WRITERS
           END-PERFORM
           CALL "rm_cob_parse_f32" USING TEXT-1 X32
           CALL "rm_cob_parse_f32" USING TEXT-3 STEP32
           MOVE 0 TO OUT32
           CALL "rm_cobol_round_decimals_f32" USING
               BY REFERENCE X32 BY VALUE 2 BY VALUE RM-HALF-EVEN
               BY VALUE RM-SHORTEST BY REFERENCE OUT32
               BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           CALL "rm_cob_parse_f32" USING TEXT-1 WANT32
           CALL "rm_cob_same_f32" USING X32 WANT32 RETURNING WS-SAME
           IF ST NOT = RM-SUCCESS OR WS-SAME NOT = 1
               PERFORM FAIL
           END-IF
           DISPLAY "COBOL: " CASE-NO " contract cases passed"
           STOP RUN.

       F32-WRITERS.
           MOVE DEC-N TO DECS
           MOVE 64 TO CAP
           MOVE ALL "?" TO TEXT-A TEXT-B
           CALL "rm_cobol_write_fixed_f32" USING
               BY REFERENCE X32 BY VALUE DECS BY VALUE MODE-N
               BY VALUE RM-SHORTEST BY REFERENCE TEXT-A
               BY VALUE CAP BY REFERENCE NEEDED
               BY REFERENCE RM-DETAIL
               RETURNING ST
           IF ST NOT = RM-SUCCESS PERFORM FAIL END-IF
           CALL "rm_cob_ref_write_f32" USING
               BY REFERENCE X32 BY VALUE DECS BY VALUE MODE-N
               BY VALUE RM-SHORTEST BY VALUE 0 BY REFERENCE TEXT-B
               BY VALUE CAP BY REFERENCE NEEDED-B
               BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           IF NEEDED NOT = NEEDED-B OR TEXT-A NOT = TEXT-B
               PERFORM FAIL
           END-IF
           MOVE ALL "?" TO TEXT-A TEXT-B
           CALL "rm_cobol_write_scientific_f32" USING
               BY REFERENCE X32 BY VALUE DECS BY VALUE MODE-N
               BY VALUE RM-SHORTEST BY REFERENCE TEXT-A
               BY VALUE CAP BY REFERENCE NEEDED
               BY REFERENCE RM-DETAIL
               RETURNING ST
           IF ST NOT = RM-SUCCESS PERFORM FAIL END-IF
           CALL "rm_cob_ref_write_f32" USING
               BY REFERENCE X32 BY VALUE DECS BY VALUE MODE-N
               BY VALUE RM-SHORTEST BY VALUE 1 BY REFERENCE TEXT-B
               BY VALUE CAP BY REFERENCE NEEDED-B
               BY REFERENCE RM-DETAIL
               RETURNING ST
           ADD 1 TO CASE-NO
           IF NEEDED NOT = NEEDED-B OR TEXT-A NOT = TEXT-B
               PERFORM FAIL
           END-IF.

       EXPECT-INPUT-ERROR.
           ADD 1 TO CASE-NO
           IF ST NOT = RM-INPUT-ERROR OR RM-DETAIL-KIND NOT = ST
               OR RM-DETAIL-ARGUMENT (1:1) = X"00"
               OR RM-DETAIL-REASON (1:1) = X"00"
               PERFORM FAIL
           END-IF.

       FAIL.
           DISPLAY "contract case " CASE-NO " failed, status " ST
           MOVE 1 TO RETURN-CODE
           STOP RUN.
