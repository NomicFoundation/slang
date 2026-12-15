// SPDX-License-Identifier: MIT
pragma solidity *;

library L {
    function external_function() external pure {}

    function missing() public view {
        // `this` in a library reaches none of its functions, not even an
        // external one.
        this.external_function;
    }
}
