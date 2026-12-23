package main;

use strict;
use warnings;
use Scalar::Util qw(blessed);
use Math::RiceMath::Rounding
    qw(round_decimals round_significant write_fixed write_scientific divide_rounded);

my ( $HALF_EVEN, $HALF_UP, $EXACT, $SHORTEST ) = ( 0, 1, 0, 1 );

print 'round_decimals exact: ',    round_decimals( 2.675, 2, $HALF_UP, $EXACT ),          "\n";
print 'round_decimals shortest: ', round_decimals( 2.675, 2, $HALF_UP, $SHORTEST ),       "\n";
print 'round_significant: ',       round_significant( 0.0125, 2, $HALF_EVEN, $SHORTEST ), "\n";
print 'write_fixed: ',             write_fixed( 1.5, 2, $HALF_EVEN, $EXACT ),             "\n";
print 'write_scientific: ',        write_scientific( 9.99, 1, $HALF_UP, $SHORTEST ),      "\n";
print 'divide_rounded: ',          divide_rounded( 7, 2, $HALF_EVEN ),                    "\n";

my $worked = eval { round_decimals( 2.5, 2, 9, $EXACT ); 1 };
if ( !$worked ) {
    my $error = $@;
    if ( blessed $error && $error->isa('Math::RiceMath::Rounding::Error') ) {
        print 'error: ', $error->kind_name, ' status ', $error->status, "\n";
    }
}

1;
