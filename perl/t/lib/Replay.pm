package Replay;

use strict;
use warnings;
no warnings 'portable';    # 64-bit hex literals in the results file

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Rounding;

our @EXPORT_OK = qw(read_results replay_line function_names);

my %MODE = (
    half_even => 0,
    half_up   => 1,
    half_down => 2,
    up        => 3,
    down      => 4,
    ceiling   => 5,
    floor     => 6,
);
my %READING = ( exact => 0, shortest => 1 );

# Fixture function name: public sub, positions of the integer arguments, kind of result.
my %FUNCTION = (
    round_decimals    => [ 'round_decimals',    [1],      'float' ],
    round_significant => [ 'round_significant', [1],      'float' ],
    round_to_multiple => [ 'round_to_multiple', [],       'float' ],
    format_fixed      => [ 'write_fixed',       [1],      'text' ],
    format_scientific => [ 'write_scientific',  [1],      'text' ],
    divide_rounded    => [ 'divide_rounded',    [ 0, 1 ], 'int' ],
);

sub function_names {
    my @name = sort keys %FUNCTION;
    return @name;
}

sub read_results {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot read $path: $!";
    my ( @row, $end );
    while ( my $line = <$fh> ) {
        chomp $line;
        my @f = split /\t/xms, $line, -1;
        if    ( $f[0] eq 'R' && @f == 8 )        { push @row, \@f }
        elsif ( $line =~ m{\AEND\s+(\d+)\z}xms ) { $end = $1 }
        elsif ( length $line )                   { croak "bad line: $line" }
    }
    close $fh or croak "cannot close $path: $!";
    return ( \@row, $end );
}

sub _bits {
    my ( $type, $value ) = @_;
    return sprintf '%08x',  unpack 'L<', pack 'f<', $value if $type eq 'f32';
    return sprintf '%016x', unpack 'Q<', pack 'd<', $value;
}

sub _float_arg {
    my ( $type, $hex ) = @_;
    return unpack 'f<', pack 'L<', hex $hex if $type eq 'f32';
    return unpack 'd<', pack 'Q<', hex $hex;
}

sub _args {
    my ( $type, $function, $text ) = @_;
    my %is_int = map { $_ => 1 } @{ $FUNCTION{$function}[1] };
    my @token  = split /,/xms, $text;
    my @arg;
    for my $i ( 0 .. $#token ) {
        my $t = $token[$i];
        if ( $is_int{$i} ) {
            $t =~ s/^i//xms or croak "integer expected: $t";
            push @arg, $t + 0;
        }
        elsif ( $t =~ /^t(\w*)$/xms ) {
            my $name = pack 'H*', $1;
            push @arg, $MODE{$name} // $READING{$name} // croak "unknown name $name";
        }
        else { push @arg, _float_arg( $type, $t ) }
    }
    return @arg;
}

# Returns the status, result and detail of a results line as the Perl sub gives them.
sub replay_line {
    my ($f) = @_;
    my ( $type, $name ) = ( $f->[1], ( split /:/xms, $f->[3] )[0] );
    my $entry = $FUNCTION{$name} or croak "unknown function $name";
    my $sub   = $entry->[0] . ( $type eq 'f32' ? '_f32' : q{} );
    my $code  = Math::RiceMath::Rounding->can($sub) or croak "no sub $sub";
    my @arg   = _args( $type, $name, $f->[4] );
    my $got   = eval { $code->(@arg) };
    if ( !defined $got ) {
        my $err = $@;
        if ( !( ref $err && $err->can('status') ) ) { croak "not an error object: $err" }
        my $field = $err->field;
        return ( $err->status, q{-}, length $field ? $field : q{-} );
    }
    my $result
        = $entry->[2] eq 'text' ? 't' . unpack 'H*', $got
        : $entry->[2] eq 'int'  ? "i$got"
        :                         _bits( $type, $got );
    return ( 0, $result, q{-} );
}

1;

__END__

=head1 NAME

Replay - helpers of the fixture replay test

=head1 DESCRIPTION

Reads the results file of the Rust core and calls the public subs of
Math::RiceMath::Rounding with the same arguments.

=cut
