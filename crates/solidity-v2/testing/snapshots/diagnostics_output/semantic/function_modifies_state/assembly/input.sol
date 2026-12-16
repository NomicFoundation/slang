// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function modifies the state in inline assembly.
contract C {
    function f() public view {
        assembly {
            pop(call(0, 0, 0, 0, 0, 0, 0))
            pop(create(0, 0, 0))
            pop(delegatecall(0, 0, 0, 0, 0, 0))
            log0(0, 0)
            log1(0, 0, 0)
            log2(0, 0, 0, 0)
            log3(0, 0, 0, 0, 0)
            log4(0, 0, 0, 0, 0, 0)
            sstore(0, 0)
        }
    }

    function inPureFunction() public pure {
        assembly {
            sstore(0, sload(0))
        }
    }
}
