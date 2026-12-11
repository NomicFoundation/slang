contract Test {
    function test() public {
        assembly {
            let b := a
        }
        uint a = 1;
    }
}
