// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function calls functions that can modify the state.
contract D {}

contract C {
    uint256 x;

    function writer() public {
        x = 1;
    }

    function payer() public payable {}

    function internal_() public view {
        writer();
    }

    function external_() public view {
        this.writer();
    }

    function payable_() public view {
        payer();
    }

    function withValue() public view {
        this.payer{value: 1}();
    }

    function pointer(function() external f) public view {
        f();
    }

    function creation() public view {
        new D();
    }

    function creationWithSalt() public view {
        new D{salt: 0}();
    }

    function lowLevel(address a) public view returns (bool success) {
        (success, ) = a.call("");
    }

    function lowLevelWithValue(address a) public view returns (bool success) {
        (success, ) = a.call{value: 1}("");
    }

    function delegated(address a) public view returns (bool success) {
        (success, ) = a.delegatecall("");
    }

    function tried() public view {
        try this.writer() {} catch {}
    }
}
