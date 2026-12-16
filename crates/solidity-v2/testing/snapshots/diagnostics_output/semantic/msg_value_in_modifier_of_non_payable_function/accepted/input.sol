// SPDX-License-Identifier: MIT
pragma solidity *;

// The modifier is invoked by `payable` functions, and by one that no call
// reaches directly.
contract C {
    modifier paid() {
        require(msg.value > 0);
        _;
    }

    constructor() payable paid {}

    function payable_() public payable paid {}

    function internal_() internal view paid {}
}
