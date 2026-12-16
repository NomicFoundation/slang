// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads the state and the environment in inline assembly.
contract C {
    function f() public pure {
        assembly {
            pop(address())
            pop(balance(0))
            pop(blockhash(0))
            pop(caller())
            pop(callvalue())
            pop(coinbase())
            extcodecopy(0, 0, 0, 0)
            pop(extcodesize(0))
            pop(gas())
            pop(gaslimit())
            pop(gasprice())
            pop(number())
            pop(origin())
            pop(sload(0))
            pop(timestamp())
        }
    }

    function nested() public pure {
        assembly {
            function uncalled() -> r {
                r := sload(0)
            }
            if sload(1) {
                mstore(0, add(sload(2), 1))
            }
        }
    }
}
