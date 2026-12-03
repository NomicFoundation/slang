pragma solidity *;

contract Test {
    function test() public {
        mstore(); // should not bind (Solidity context)
        assembly {
            mstore(0, 0) // should bind correctly (Yul context)
        }
    }
}
