// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    uint internal internal_variable;
    uint public public_variable;

    function missing() public view returns (uint) {
        // Only a public state variable has a getter reachable through `this`.
        return this.internal_variable();
    }

    function present() public view returns (uint) {
        return this.public_variable();
    }
}
