       >>SOURCE FORMAT FREE
identification division.
program-id. SHARED-RECORD.
data division.
working-storage section.
01 display-number pic 9(4) value 15.
01 display-text redefines display-number pic x(4).
01 display-prefix redefines display-number pic x(2).
01 text-first pic x(3) value "031".
01 text-number redefines text-first pic 9(3).
01 signed-number pic s9(3) value -123.
01 signed-text redefines signed-number pic x(3).
01 separate-number pic s9(3) sign leading separate value -741.
01 separate-text redefines separate-number pic x(4).
01 binary-number pic s9(4) usage is comp value -258.
01 binary-text redefines binary-number pic x(2).
01 packed-number pic s9(3)v99 comp-3 value -123.45.
01 packed-text redefines packed-number pic x(3).
01 unsigned-text pic x(2) value x"123f".
01 unsigned-packed redefines unsigned-text pic 9(3) packed-decimal.
01 large-number pic 9(18) comp value 123456789012345678.
01 large-bytes redefines large-number pic x(8).
01 original-record.
   05 identifier-number pic 9(2) value 29.
   05 filler pic x value ":".
   05 description-text pic x(4) value "ORIG".
01 alternate-record redefines original-record.
   05 prefix-text pic x(3).
   05 suffix-text pic x(4).
01 extended-record redefines original-record pic x(9).
01 nested-record.
   05 before-byte pic x value "L".
   05 nested-text pic xx value "10".
   05 nested-number redefines nested-text pic 99.
   05 after-byte pic x value "R".
01 nested-bytes redefines nested-record pic x(4).
01 unicode-text pic x(4) value "é".
01 unicode-bytes redefines unicode-text pic x(4).
01 byte-order pic 999.
procedure division.
    display "[" display-text "][" text-number "]"
    move "0042" to display-text
    add 3 to display-number
    move "12" to display-prefix
    display "[" display-number "][" display-text "]"
    move 77 to text-number
    display "[" text-first "]"
    move "ABC" to text-first
    if text-number is numeric
        display "BAD"
    else
        display "[" text-number "]"
    end-if
    display "[" signed-text "][" separate-text "]"
    move "49q" to signed-text
    add 1 to signed-number
    move "+018" to separate-text
    display "[" signed-number "][" signed-text "][" separate-number "]"
    display "[" binary-text "][" packed-text "][" unsigned-packed "]"
    move x"fffe" to binary-text
    add 25 to binary-number
    move x"45678d" to packed-text
    compute packed-number rounded = packed-number + 0.005
    add 1 to unsigned-packed
    display "[" binary-number "][" binary-text "][" packed-number
            "][" packed-text "][" unsigned-text "]"
    add 1 to large-number
    display "[" large-number "][" large-bytes "]"
    display "[" prefix-text "][" suffix-text "][" extended-record "]"
    move "34!" to prefix-text
    move "NEXT" to suffix-text
    display "[" identifier-number "][" original-record "]"
    move "56#ALL!XY" to extended-record
    display "[" identifier-number "][" description-text
            "][" alternate-record "]"
    initialize original-record
    display "[" identifier-number "][" original-record "][" extended-record "]"
    initialize alternate-record
    display "[" alternate-record "]"
    add 5 to nested-number
    display "[" nested-bytes "]"
    move "Q88Z" to nested-bytes
    display "[" before-byte "][" nested-number "][" after-byte "]"
    if unicode-bytes = "é"
        display "[" unicode-bytes(1:2) "]"
    end-if
    move x"80ffa031" to unicode-bytes
    move function ord(unicode-text(2:1)) to byte-order
    display "[" unicode-text "]" byte-order
    move function char(161) to unicode-bytes
    display "[" unicode-text "]"
    move high-values to unicode-bytes
    display "[" unicode-text "]"
    stop run.
