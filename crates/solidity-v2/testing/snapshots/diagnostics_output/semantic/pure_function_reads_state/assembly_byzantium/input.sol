// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function uses the assembly built-ins Byzantium to Istanbul add.
contract C {
    function f() public pure {
        assembly {
            pop(staticcall(0, 0, 0, 0, 0, 0))
            pop(extcodehash(0))
            pop(chainid())
            pop(selfbalance())
        }
    }
}
