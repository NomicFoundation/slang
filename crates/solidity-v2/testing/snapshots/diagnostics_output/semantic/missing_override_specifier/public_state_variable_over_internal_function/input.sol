// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function foo() internal virtual view returns (uint) {
        return 5;
    }
}

contract X is A {
    // https://github.com/argotorg/solidity/blob/v0.8.0/test/libsolidity/syntaxTests/inheritance/override/public_var_no_override_but_function.sol
    // The getter overrides an internal function, without `override`.
    uint public foo;
}
