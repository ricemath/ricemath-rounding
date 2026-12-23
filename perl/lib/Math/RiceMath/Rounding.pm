package Math::RiceMath::Rounding;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Rounding - Perl binding of the RiceMath rounding C library

=head1 SYNOPSIS

    use Math::RiceMath::Rounding;
    print $Math::RiceMath::Rounding::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the rounding crate with FFI::Platypus.
Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
