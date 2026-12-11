// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function internal_function() internal pure {}

    function external_function() external pure {}

    function missing() public view {
        // Only externally visible members are reachable through `this`.
        this.internal_function();
    }

    function present() public view {
        this.external_function();
    }
}
