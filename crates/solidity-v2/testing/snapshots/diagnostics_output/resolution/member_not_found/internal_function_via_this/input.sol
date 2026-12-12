// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function internal_function() internal {}

    function public_function() public {}

    function missing() public {
        // Only `external` and `public` members are reachable through `this`.
        this.internal_function();
    }

    function present() public {
        this.public_function();
    }
}
