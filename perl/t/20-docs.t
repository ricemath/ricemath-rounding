package main;

use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;
use Test2::V0;

my $root   = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my $lib    = File::Spec->catdir( $root, 'perl', 'lib' );
my $doc    = File::Spec->catfile( $root, 'docs', 'perl.md' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "cannot close $path: $!";
    return $text;
}

my @export;
{
    local @INC = ( $lib, @INC );
    my $loaded = eval { require Math::RiceMath::Rounding; 1 };
    if ( !$loaded ) {
        skip_all('Math::RiceMath::Rounding does not load (FFI::Platypus is missing?)');
    }
    @export = @Math::RiceMath::Rounding::EXPORT_OK;
}

my $document = slurp($doc);
my $source   = slurp($script);

# The first perl block of the document is the script.
my ($perl_block) = $document =~ m{^```perl\n(.*?)^```\n}xmsg;
ok( defined $perl_block, 'the document has a perl block' );
is( $perl_block, $source, 'the perl block equals perl/examples/example.pl' );

# The text block after the marker is the output of the script.
my ($want) = $document =~ m{\Q$marker\E\s*\n```text\n(.*?)^```\n}xms;
ok( defined $want, 'the document has a text block after the marker' );

# Every name of @EXPORT_OK is in the document.
ok( scalar @export, 'the module has exports' );
for my $name ( sort @export ) {
    like( $document, qr{\b\Q$name\E\b}xms, "the document names $name" );
}

# Run the example and compare line by line.
open my $pipe, '-|', $^X, "-I$lib", $script or croak "cannot run $script: $!";
my $got = do { local $/ = undef; <$pipe> };
close $pipe;
is( $?, 0, 'the example exits with 0' );
my @got  = split /\n/xms, $got;
my @want = defined $want ? split( /\n/xms, $want ) : ();
is( scalar @got, scalar @want, 'the output has the lines of the document' );

for my $i ( 0 .. ( $#got > $#want ? $#got : $#want ) ) {
    is( $got[$i], $want[$i], 'output line ' . ( $i + 1 ) );
}

done_testing;

1;
