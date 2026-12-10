// SPDX-License-Identifier: MIT
pragma solidity *;

// A call names a declared Yul function.
contract C {
    function f() public pure {
        assembly {
            function helper() {}
            helper()
        }
    }
}
