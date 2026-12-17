// SPDX-License-Identifier: MIT
pragma solidity *;

// The modifier is invoked by functions that a call reaches directly and that
// are not `payable`.
contract C {
    modifier paid() {
        require(msg.value > 0);
        _;
    }

    constructor() paid {}

    function nonPayable() public paid {}

    function view_() external view paid {}
}
