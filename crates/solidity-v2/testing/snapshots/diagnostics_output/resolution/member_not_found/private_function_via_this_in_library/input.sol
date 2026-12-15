// SPDX-License-Identifier: MIT
pragma solidity *;

library L {
    function private_function() private pure {}

    function missing() public view {
        // `this` in a library reaches none of its functions, private ones
        // included.
        this.private_function;
    }
}
