use crate::piece::Piece;

impl Piece {
    pub fn get_empty_matrix (&mut self) -> Vec<Vec<u8>> {
        let mut matrix: Vec<Vec<u8>> = vec![];

        for line in self.matrix.iter() {
            let tmp: Vec<u8> = vec![0; line.len()];
            matrix.push(tmp);
        }

        matrix
    }

    pub fn get_tile_index (value: u8) -> u8 {
        if value > 0 {
            return value - 1;
        }
        value
    }
}
