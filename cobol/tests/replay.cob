      *> Given the repository fixtures (tests/fixtures/values.tsv),
      *> when COBOL calls the C library for each row, then each result
      *> or status agrees with the row.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  FIXTURE.
       01  FIX-LINE                   PIC X(1024).
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMDETAIL.
       01  WS-PATH                    PIC X(256).
       01  WS-ROWS                    BINARY-LONG UNSIGNED VALUE 0.
       01  WS-EOF                     PIC 9 VALUE 0.
       01  C-FUNC                     PIC X(32).
       01  C-ARGS                     PIC X(600).
       01  C-ERR                      PIC X(32).
       01  C-VALUE                    PIC X(400).
       01  C-SCALE                    PIC X(32).
       01  ARGS.
           05  ARG                    PIC X(120) OCCURS 5 TIMES.
       01  WANT-STATUS                BINARY-LONG SIGNED.
       01  STATUS-OUT                 BINARY-LONG SIGNED.
       01  WS-MODE                    BINARY-LONG SIGNED.
       01  WS-READING                 BINARY-LONG SIGNED.
       01  WS-DEC                     BINARY-LONG SIGNED.
       01  WS-FIG                     BINARY-LONG UNSIGNED.
       01  WS-TMP64                   BINARY-DOUBLE SIGNED.
       01  WS-A                       BINARY-DOUBLE SIGNED.
       01  WS-B                       BINARY-DOUBLE SIGNED.
       01  WS-WANT-INT                BINARY-DOUBLE SIGNED.
       01  WS-OUT-INT                 BINARY-DOUBLE SIGNED.
       01  X64                        COMP-2.
       01  STEP64                     COMP-2.
       01  OUT64                      COMP-2.
       01  WANT64                     COMP-2.
       01  X32                        COMP-1.
       01  STEP32                     COMP-1.
       01  OUT32                      COMP-1.
       01  WANT32                     COMP-1.
       01  WS-SAME                       BINARY-LONG SIGNED.
       01  WS-TEXT                    PIC X(4096).
       01  WS-CAP                     BINARY-C-LONG UNSIGNED VALUE 4096.
       01  WS-NEEDED                  BINARY-C-LONG UNSIGNED.
       01  WS-LEN                     BINARY-LONG SIGNED.
       01  WS-NAME                    PIC X(32).
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT WS-PATH FROM COMMAND-LINE
           IF WS-PATH = SPACES
               MOVE "../tests/fixtures/values.tsv" TO WS-PATH
           END-IF
           OPEN INPUT FIXTURE
           READ FIXTURE AT END MOVE 1 TO WS-EOF END-READ
           READ FIXTURE AT END MOVE 1 TO WS-EOF END-READ
           PERFORM UNTIL WS-EOF = 1
               READ FIXTURE
                   AT END MOVE 1 TO WS-EOF
                   NOT AT END
                       IF FIX-LINE NOT = SPACES
                           ADD 1 TO WS-ROWS
                           PERFORM ONE-ROW
                       END-IF
               END-READ
           END-PERFORM
           CLOSE FIXTURE
           IF WS-ROWS = 0
               DISPLAY "no fixture rows"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "COBOL: " WS-ROWS " fixture rows passed"
           STOP RUN.

       ONE-ROW.
           MOVE SPACES TO C-FUNC C-ARGS C-ERR C-VALUE C-SCALE
           UNSTRING FIX-LINE DELIMITED BY X"09"
               INTO C-FUNC C-ARGS C-ERR C-VALUE C-SCALE
           END-UNSTRING
           MOVE SPACES TO ARGS
           UNSTRING C-ARGS DELIMITED BY ";"
               INTO ARG (1) ARG (2) ARG (3) ARG (4) ARG (5)
           END-UNSTRING
           EVALUATE C-ERR
               WHEN SPACES MOVE RM-SUCCESS TO WANT-STATUS
               WHEN "input" MOVE RM-INPUT-ERROR TO WANT-STATUS
               WHEN "overflow" MOVE RM-OVERFLOW TO WANT-STATUS
               WHEN OTHER PERFORM FAIL
           END-EVALUATE
           MOVE ALL "?" TO WS-TEXT
           MOVE 0 TO WS-NEEDED
           EVALUATE C-FUNC
               WHEN "divide_rounded" PERFORM DO-DIVIDE
               WHEN "format_fixed" PERFORM DO-FORMAT
               WHEN "format_scientific" PERFORM DO-FORMAT
               WHEN "round_decimals" PERFORM DO-FLOAT
               WHEN "round_significant" PERFORM DO-FLOAT
               WHEN "round_to_multiple" PERFORM DO-FLOAT
               WHEN OTHER PERFORM FAIL
           END-EVALUATE
           IF STATUS-OUT NOT = WANT-STATUS
               PERFORM FAIL
           END-IF
           IF RM-DETAIL-KIND NOT = STATUS-OUT
               PERFORM FAIL
           END-IF
           IF STATUS-OUT NOT = 0
               IF RM-DETAIL-ARGUMENT (1:1) = X"00"
                   OR RM-DETAIL-REASON (1:1) = X"00"
                   PERFORM FAIL
               END-IF
           ELSE
               PERFORM CHECK-RESULT
           END-IF.

       MODE-CODE.
           EVALUATE WS-NAME
               WHEN "half_even" MOVE RM-HALF-EVEN TO WS-MODE
               WHEN "half_up" MOVE RM-HALF-UP TO WS-MODE
               WHEN "half_down" MOVE RM-HALF-DOWN TO WS-MODE
               WHEN "up" MOVE RM-UP TO WS-MODE
               WHEN "down" MOVE RM-DOWN TO WS-MODE
               WHEN "ceiling" MOVE RM-CEILING TO WS-MODE
               WHEN "floor" MOVE RM-FLOOR TO WS-MODE
               WHEN OTHER PERFORM FAIL
           END-EVALUATE.

       READING-CODE.
           EVALUATE WS-NAME
               WHEN "exact" MOVE RM-EXACT TO WS-READING
               WHEN "shortest" MOVE RM-SHORTEST TO WS-READING
               WHEN OTHER PERFORM FAIL
           END-EVALUATE.

       DO-DIVIDE.
           CALL "rm_cob_parse_i64" USING ARG (1) WS-A
           CALL "rm_cob_parse_i64" USING ARG (2) WS-B
           MOVE ARG (3) TO WS-NAME
           PERFORM MODE-CODE
           MOVE 0 TO WS-OUT-INT
           CALL "rm_rounding_divide_rounded" USING
               BY VALUE WS-A BY VALUE WS-B BY VALUE WS-MODE
               BY REFERENCE WS-OUT-INT BY REFERENCE RM-DETAIL
               RETURNING STATUS-OUT
           END-CALL.

       DO-FORMAT.
           CALL "rm_cob_parse_f64" USING ARG (1) X64
           CALL "rm_cob_parse_i64" USING ARG (2) WS-TMP64
           MOVE WS-TMP64 TO WS-FIG
           MOVE ARG (3) TO WS-NAME
           PERFORM MODE-CODE
           MOVE ARG (4) TO WS-NAME
           PERFORM READING-CODE
           IF C-FUNC = "format_fixed"
               CALL "rm_rounding_write_fixed" USING
                   BY VALUE X64 BY VALUE WS-FIG BY VALUE WS-MODE
                   BY VALUE WS-READING BY REFERENCE WS-TEXT
                   BY VALUE WS-CAP BY REFERENCE WS-NEEDED
                   BY REFERENCE RM-DETAIL
                   RETURNING STATUS-OUT
               END-CALL
           ELSE
               CALL "rm_rounding_write_scientific" USING
                   BY VALUE X64 BY VALUE WS-FIG BY VALUE WS-MODE
                   BY VALUE WS-READING BY REFERENCE WS-TEXT
                   BY VALUE WS-CAP BY REFERENCE WS-NEEDED
                   BY REFERENCE RM-DETAIL
                   RETURNING STATUS-OUT
               END-CALL
           END-IF.

       DO-FLOAT.
           MOVE ARG (4) TO WS-NAME
           PERFORM MODE-CODE
           MOVE ARG (5) TO WS-NAME
           PERFORM READING-CODE
           CALL "rm_cob_parse_f64" USING ARG (2) X64
           CALL "rm_cob_parse_f32" USING ARG (2) X32
           IF C-FUNC = "round_to_multiple"
               CALL "rm_cob_parse_f64" USING ARG (3) STEP64
               CALL "rm_cob_parse_f32" USING ARG (3) STEP32
           ELSE
               CALL "rm_cob_parse_i64" USING ARG (3) WS-TMP64
               MOVE WS-TMP64 TO WS-DEC
               MOVE WS-TMP64 TO WS-FIG
           END-IF
           MOVE 0 TO OUT64 OUT32
           IF ARG (1) = "f32"
               EVALUATE C-FUNC
                   WHEN "round_decimals"
                       CALL "rm_cobol_round_decimals_f32" USING
                           BY REFERENCE X32 BY VALUE WS-DEC BY VALUE WS-MODE
                           BY VALUE WS-READING BY REFERENCE OUT32
                           BY REFERENCE RM-DETAIL
                           RETURNING STATUS-OUT
                       END-CALL
                   WHEN "round_significant"
                       CALL "rm_cobol_round_significant_f32" USING
                           BY REFERENCE X32 BY VALUE WS-FIG BY VALUE WS-MODE
                           BY VALUE WS-READING BY REFERENCE OUT32
                           BY REFERENCE RM-DETAIL
                           RETURNING STATUS-OUT
                       END-CALL
                   WHEN OTHER
                       CALL "rm_cobol_round_to_multiple_f32" USING
                           BY REFERENCE X32 BY REFERENCE STEP32 BY VALUE WS-MODE
                           BY VALUE WS-READING BY REFERENCE OUT32
                           BY REFERENCE RM-DETAIL
                           RETURNING STATUS-OUT
                       END-CALL
               END-EVALUATE
           ELSE
               EVALUATE C-FUNC
                   WHEN "round_decimals"
                       CALL "rm_rounding_round_decimals" USING
                           BY VALUE X64 BY VALUE WS-DEC BY VALUE WS-MODE
                           BY VALUE WS-READING BY REFERENCE OUT64
                           BY REFERENCE RM-DETAIL
                           RETURNING STATUS-OUT
                       END-CALL
                   WHEN "round_significant"
                       CALL "rm_rounding_round_significant" USING
                           BY VALUE X64 BY VALUE WS-FIG BY VALUE WS-MODE
                           BY VALUE WS-READING BY REFERENCE OUT64
                           BY REFERENCE RM-DETAIL
                           RETURNING STATUS-OUT
                       END-CALL
                   WHEN OTHER
                       CALL "rm_rounding_round_to_multiple" USING
                           BY VALUE X64 BY VALUE STEP64 BY VALUE WS-MODE
                           BY VALUE WS-READING BY REFERENCE OUT64
                           BY REFERENCE RM-DETAIL
                           RETURNING STATUS-OUT
                       END-CALL
               END-EVALUATE
           END-IF.

       CHECK-RESULT.
           IF RM-DETAIL NOT = LOW-VALUES
               PERFORM FAIL
           END-IF
           EVALUATE C-FUNC
               WHEN "divide_rounded"
                   CALL "rm_cob_parse_i64" USING C-VALUE WS-WANT-INT
                   IF WS-OUT-INT NOT = WS-WANT-INT
                       PERFORM FAIL
                   END-IF
               WHEN "format_fixed"
                   PERFORM CHECK-TEXT
               WHEN "format_scientific"
                   PERFORM CHECK-TEXT
               WHEN OTHER
                   IF ARG (1) = "f32"
                       CALL "rm_cob_parse_f32" USING C-VALUE WANT32
                       CALL "rm_cob_same_f32" USING OUT32 WANT32
                           RETURNING WS-SAME
                   ELSE
                       CALL "rm_cob_parse_f64" USING C-VALUE WANT64
                       CALL "rm_cob_same_f64" USING OUT64 WANT64
                           RETURNING WS-SAME
                   END-IF
                   IF WS-SAME NOT = 1
                       PERFORM FAIL
                   END-IF
           END-EVALUATE.

       CHECK-TEXT.
           MOVE 0 TO WS-LEN
           INSPECT C-VALUE TALLYING WS-LEN
               FOR CHARACTERS BEFORE INITIAL SPACE
           IF WS-NEEDED NOT = WS-LEN OR WS-LEN = 0
               PERFORM FAIL
           END-IF
           IF WS-TEXT (1:WS-LEN) NOT = C-VALUE (1:WS-LEN)
               PERFORM FAIL
           END-IF
           IF WS-TEXT (WS-LEN + 1:1) NOT = "?"
               PERFORM FAIL
           END-IF.

       FAIL.
           DISPLAY "row " WS-ROWS " failed: " FUNCTION TRIM(FIX-LINE)
           MOVE 1 TO RETURN-CODE
           STOP RUN.
