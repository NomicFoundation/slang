// SPDX-License-Identifier: MIT
pragma solidity *;

contract B {
    function internal_function() internal pure {}

    function public_function() public pure {}
}

contract C is B {
    function missing() public view {
        // An inherited internal function is not externally visible either.
        this.internal_function();
    }

    function present() public view {
        this.public_function();
    }
}
