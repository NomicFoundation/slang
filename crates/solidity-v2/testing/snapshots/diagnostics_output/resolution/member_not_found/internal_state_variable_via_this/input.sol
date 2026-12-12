// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    uint256 internal internal_variable;

    uint256 public public_variable;

    function missing() public view returns (uint256) {
        // An `internal` state variable has no getter to call through `this`.
        return this.internal_variable();
    }

    function present() public view returns (uint256) {
        return this.public_variable();
    }
}
