// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function reads the slot of a local storage pointer.
contract C {
    uint256[] a;

    function f() public view returns (uint256 r) {
        uint256[] storage p = a;
        assembly {
            function g() -> v {
                v := p.slot
            }
            r := g()
        }
    }
}
