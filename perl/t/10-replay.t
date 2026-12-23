package main;

use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;

use Replay qw(read_results replay_line function_names);

my $path = $ENV{RICEMATH_ROUNDING_RESULTS}
    or die "RICEMATH_ROUNDING_RESULTS is not set: it names the fixture results file\n";

my ( $rows, $end ) = read_results($path);
ok( defined $end, 'the file has an END line' );
is( scalar @{$rows}, $end, 'the R count equals END' );

my ( %seen, @diff, $same );
for my $f ( @{$rows} ) {
    my ( $status, $result, $detail ) = replay_line($f);
    $seen{ ( split /:/xms, $f->[3] )[0] }++;
    if ( $status == $f->[6] && $result eq $f->[5] && $detail eq $f->[7] ) { $same++; next }
    push @diff, "$f->[3]: want $f->[6] $f->[5] $f->[7], got $status $result $detail";
}
note 'replayed '
    . ( $same // 0 ) . ' of '
    . scalar @{$rows}
    . ' lines; differences '
    . scalar @diff;
diag $_ for @diff[ 0 .. ( @diff > 10 ? 9 : $#diff ) ];
is( scalar @diff, 0, 'every line has the same status, bits and detail' );
ok( $seen{$_}, "function $_ has a line" ) for function_names();

done_testing;

1;
