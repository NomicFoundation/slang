// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function foo(uint) internal virtual pure returns (uint) {
        return 5;
    }
}

contract X is A {
    // https://github.com/argotorg/solidity/blob/v0.8.0/test/libsolidity/syntaxTests/inheritance/override/public_var_same_name_but_different_args.sol
    // The getter `foo()` has different parameters from `foo(uint)`, so it doesn't override it.
    uint public foo;
}
