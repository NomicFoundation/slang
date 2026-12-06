// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    uint256 msg;

    function f() public pure {
        assembly {
            // A declaration in scope is found before the Solidity global it shadows.
            let s := msg.slot
        }
    }
}
