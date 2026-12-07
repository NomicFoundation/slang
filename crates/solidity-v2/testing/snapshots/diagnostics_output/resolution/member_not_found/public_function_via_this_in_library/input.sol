// SPDX-License-Identifier: MIT
pragma solidity *;

library L {
    function public_function() public pure {}

    function missing() public view {
        // `this` in a library reaches none of its functions, not even a
        // public one.
        this.public_function;
    }
}
