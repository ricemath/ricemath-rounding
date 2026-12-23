package Math::RiceMath::Rounding::FFI;

use strict;
use warnings;

use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::Rounding::Error;

our $VERSION = '0.0.0';

{

    ## no critic (Modules::ProhibitMultiplePackages) -- the record class is internal to the loader
    package Math::RiceMath::Rounding::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        sint32       => 'kind',
        'string(32)' => 'argument',
        'string(80)' => 'reason',
    );
}

my $FFI;

sub library_path {
    my ($root) = @_;
    my @tried;
    my $env = $ENV{RICEMATH_ROUNDING_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        push @tried, "RICEMATH_ROUNDING_LIB=$env";
    }
    else {
        push @tried, 'RICEMATH_ROUNDING_LIB (not set)';
    }
    my $ext = $^O eq 'darwin' ? 'dylib' : 'so';
    $root //= abs_path( File::Spec->catdir( dirname(__FILE__), ('..') x 5 ) );
    my $path = File::Spec->catfile( $root, 'target', 'release', "libricemath_rounding_capi.$ext" );
    return $path if -f $path;
    push @tried, $path;
    Math::RiceMath::Rounding::Error::LibraryNotFound->throw(
        status    => -1,
        kind      => -1,
        kind_name => 'LibraryNotFound',
        reason    => 'C library not found; tried ' . join( ' and ', @tried ),
    );
    return;
}

sub ffi {
    return $FFI if $FFI;
    my $path = library_path();
    my $ffi  = FFI::Platypus->new( api => 2, lib => $path );
    $ffi->type( 'record(Math::RiceMath::Rounding::FFI::Detail)*' => 'detail_p' );
    $FFI = $ffi;
    return $FFI;
}

sub new_detail { return Math::RiceMath::Rounding::FFI::Detail->new }

1;

__END__

=head1 NAME

Math::RiceMath::Rounding::FFI - internal FFI::Platypus loader

=head1 DESCRIPTION

Internal module. It finds the C library and defines the detail record.
The path comes from the variable RICEMATH_ROUNDING_LIB, else from
F<target/release/libricemath_rounding_capi.so> (F<.dylib> on macOS)
under the repository root.
A missing library throws Math::RiceMath::Rounding::Error::LibraryNotFound.

=head1 FUNCTIONS

=over

=item library_path([$root])

Returns the path of the C library or throws.

=item ffi

Returns the shared FFI::Platypus object (API level 2).

=item new_detail

Returns a new zeroed detail record.

=back

=head1 LICENSE

MIT OR Apache-2.0

=cut
