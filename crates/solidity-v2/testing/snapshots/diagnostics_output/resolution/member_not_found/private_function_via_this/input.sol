// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function private_function() private {}

    function external_function() external {}

    function missing() public {
        // Only `external` and `public` members are reachable through `this`.
        this.private_function();
    }

    function present() public {
        this.external_function();
    }
}
