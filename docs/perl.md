# Perl: `Math::RiceMath::Cgt`

## Status

The dist `perl/` (`Math::RiceMath::Cgt`, version 0.1.0) is not on CPAN. The owner makes the first
release. Use it from a checkout of this repository.

## Why this route

The dist is a pure-Perl port of the Rust API. It needs no compiler, no C library and no XS. It
needs Perl 5.20 or newer and no module outside the Perl core; the tests use `Test2::V0`. Every
result is exact: 64-bit values are plain integers, and larger values use `Math::BigInt`.

## Setup

Run these commands in the `perl/` folder:

```sh
perl Makefile.PL
make
make test
```

To use the code without an install, run `perl -Iperl/lib script.pl` from the repository root. Load
a module and import the functions that you need:

```perl
use Math::RiceMath::Cgt qw(nim_product wythoff_pair);
```

Each function is also in its own module, for example `Math::RiceMath::Cgt::Nim`.

## API

Every function is exported on request by `Math::RiceMath::Cgt` (`@EXPORT_OK`). A "heap" is an
unsigned 64-bit integer. A "heaps" argument is an array reference of heaps. "Dyadic" is a
`Math::RiceMath::Cgt::Dyadic` object (`new( $num, $exp )` is `$num / 2**$exp`). A function with
an `$out` argument writes into that array reference.

| Function | Arguments | Result |
|---|---|---|
| `blue_red_string_value` | `$blue`: array reference of booleans, ground first, true is blue | Dyadic value |
| `green_tree_value` | `$parent`: array reference of parent indices | nimber |
| `green_graph_value` | `$edges`: array reference of pairs of vertex labels (0 is ground) | nimber |
| `nim_product` | `$a`, `$b` | nim product |
| `nim_square` | `$a` | nim square |
| `nim_power` | `$a`, `$e` | `$a` to the nim power `$e` |
| `nim_inverse` | `$a` (not 0) | nim inverse |
| `nim_sqrt` | `$a` | nim square root |
| `nim_trace` | `$a` | 0 or 1 |
| `nim_order` | `$a` (not 0) | least `n` of at least 1 with `$a` to the power `n` equal to 1 |
| `nim_discrete_log` | `$base`, `$a` | least `x` with `$base` to the power `x` equal to `$a` |
| `nim_is_primitive` | `$a` | 1 or 0 |
| `nim_product_128` | `$a`, `$b` below 2**128 (number, decimal string or `Math::BigInt`) | `Math::BigInt` |
| `nim_square_128` | `$a` | `Math::BigInt` |
| `nim_power_128` | `$a`, `$e` | `Math::BigInt` |
| `nim_inverse_128` | `$a` (not 0) | `Math::BigInt` |
| `nim_winning_move` | `$heaps` | `[ index, new size ]`, or the empty list |
| `misere_nim_is_p_position` | `$heaps` | 1 or 0 |
| `moore_nim_is_p_position` | `$heaps`, `$k` (at least 1) | 1 or 0 |
| `staircase_nim_winning_move` | `$coins` | `[ step, coins moved ]`, or the empty list |
| `lasker_nim_grundy` | `$n` | Grundy value |
| `lasker_nim_is_p_position` | `$heaps` | 1 or 0 |
| `octal_grundy` | `$code`, `$out` | fills `$out` |
| `octal_period` | `$code`, `$out` | `[ preperiod, period ]`, or the empty list |
| `hex_grundy` | `$code`, `$out` | fills `$out` |
| `subtraction_grundy` | `$moves` (increasing integers in 1..64), `$out` | fills `$out`, returns 1 |
| `subtraction_period` | `$moves` | `[ preperiod, period ]` |
| `birthday` | `$x` (Dyadic) | birthday |
| `simplest_between` | `$lo`, `$hi` (Dyadic, or undef for no bound) | simplest Dyadic strictly between |
| `sign_expansion` | `$x`, `$out` | fills `$out`, returns its length |
| `from_sign_expansion` | `$signs`: array reference of 1 and -1 | Dyadic |
| `canonical_options` | `$x` | list `( $left, $right )` |
| `thermograph_of_number` | `$x` (Dyadic) | thermograph object |
| `thermograph` | `$left`, `$right`: array references of thermographs | thermograph object |
| `wythoff_pair` | `$k` | list `( $a, $b )`, the `$k`-th P-position |
| `is_wythoff_p_position` | `$a`, `$b` | 1 or 0 |
| `wythoff_winning_move` | `$a`, `$b` | `( $x, $y )`, or the empty list |

The two names `Math::RiceMath::Cgt::Error` and `Math::RiceMath::Cgt::Dyadic` in `@EXPORT_OK` are
the modules of the error classes and of the exact dyadic numbers; load them with `use`.

A thermograph object has the methods `mast`, `temperature`, `left_wall` and `right_wall`.

## Errors

A function throws an object, not a string. The classes are `Math::RiceMath::Cgt::Error::InvalidInput`
(methods `name` and `reason`) and `Math::RiceMath::Cgt::Error::NoValue` (method `reason`); both
inherit from `Math::RiceMath::Cgt::Error` (methods `kind` and `message`). The object turns into its
message in a string. Catch it with `eval` and test the class with `->isa`, as the example does.

## Lint and tests

`tools/gate.sh` runs these Perl steps:

1. `perl -c` and `podchecker` on every Perl file in `perl/`.
2. `perlcritic` at severity 3 with `perl/.perlcriticrc` (the gate also checks that every exception
   has a policy name and a reason).
3. `perltidy` with `perl/.perltidyrc` shows no change.
4. `prove -I perl/lib -r perl/t` runs every test in `perl/t/`, with `Test2::V0`.

A lint exception has this form, and no other:

```perl
my $x = f();    ## no critic (Policy::Name) -- reason
```

The test `perl/t/20-docs.t` runs the example and compares its output with this document. The test
`perl/t/21-dist.t` builds the dist in a temporary copy: `perl Makefile.PL`, `make distcheck` and
`make dist`.

## Example

The script `perl/examples/example.pl`:

```perl
#!/usr/bin/env perl

use strict;
use warnings;

use English qw(-no_match_vars);
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt qw(
    nim_product nim_inverse nim_winning_move wythoff_pair subtraction_grundy birthday
);

# Nimber product.
print 'nim_product(3, 7) = ', nim_product( 3, 7 ), "\n";

# Winning move in nim: [heap index, new heap size].
my $move = nim_winning_move( [ 3, 4, 5 ] );
print "nim_winning_move([3, 4, 5]) = [@{$move}]\n";

# The second P-position of Wythoff's game.
my @pair = wythoff_pair(2);
print "wythoff_pair(2) = (@pair)\n";

# Grundy values of the subtraction game with moves 1, 3 and 4.
my @grundy = (0) x 8;
subtraction_grundy( [ 1, 3, 4 ], \@grundy );
print "subtraction_grundy([1, 3, 4]) = @grundy\n";

# Birthday of the dyadic number 3/4.
my $x = Math::RiceMath::Cgt::Dyadic->new( 3, 2 );
print 'birthday(3/4) = ', birthday($x), "\n";

# An error is an object: test it with isa.
my $ok = eval { nim_inverse(0); 1 };
if ( !$ok ) {
    my $error = $EVAL_ERROR;
    if ( ref $error && $error->isa('Math::RiceMath::Cgt::Error::InvalidInput') ) {
        print 'caught: ', $error->name, ' - ', $error->reason, "\n";
    }
}
```

<!-- expected output of perl/examples/example.pl -->

```text
nim_product(3, 7) = 14
nim_winning_move([3, 4, 5]) = [0 1]
wythoff_pair(2) = (3 5)
subtraction_grundy([1, 3, 4]) = 0 1 0 1 2 3 2 0
birthday(3/4) = 3
caught: a - the nimber 0 has no inverse
```
