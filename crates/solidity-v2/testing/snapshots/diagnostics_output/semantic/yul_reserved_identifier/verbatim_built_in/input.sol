// SPDX-License-Identifier: MIT
pragma solidity *;

// `verbatim_1i_1o`, a built-in of Yul objects, is not reserved.
contract C {
    function f() public pure {
        assembly {
            let verbatim_1i_1o := 1
        }
    }
}
