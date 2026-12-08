pub mod mat4 {

    use crate::Vec3;

    #[derive(Debug, PartialEq, Clone)]
    pub struct Mat4 {
        pub matrix: [[f32; 4]; 4],
    }

    impl Mat4 {
        ///
        /// The 'new()' function creates a 4x4 matrix, every value is defaulted to 0.
        ///
        pub fn new() -> Mat4 {
            Mat4 {
                matrix: [[0.0; 4]; 4],
            }
        }
        ///
        /// The 'identity()' function created a 4x4 identity matrix. Multiplying
        /// any vector/matrix by the identity matrix returns the original vector/matrix
        ///
        pub fn identity() -> Mat4 {
            let mut result = Mat4::new();

            for i in 0..4 {
                result.matrix[i][i] = 1.0;
            }

            result
        }
        ///
        /// The 'translate()' function translates the matrix by a given vector.
        ///
        pub fn translate(matrix: Mat4, rhs: &Vec3) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][3] += rhs.x;
            mat.matrix[1][3] += rhs.y;
            mat.matrix[2][3] += rhs.z;

            mat
        }
        ///
        /// The 'scale()' function scales the matrix by a given vector.
        /// Every vector/matrix multiplied by a scaled matrix will scale
        /// the vector/matrix.
        ///
        pub fn scale(matrix: Mat4, rhs: &Vec3) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][0] *= rhs.x;
            mat.matrix[1][1] *= rhs.y;
            mat.matrix[2][2] *= rhs.z;

            mat
        }
        ///
        /// The 'rotate_x()' function rotates the matrix around the x axis
        ///
        pub fn rotate_x(matrix: Mat4, angle: f32) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[1][1] = angle.cos();
            mat.matrix[2][1] = angle.sin();

            mat.matrix[1][2] = -angle.sin();
            mat.matrix[2][2] = angle.cos();

            mat
        }
        pub fn rotate_y(matrix: Mat4, angle: f32) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][0] = angle.cos();
            mat.matrix[0][2] = -angle.sin();

            mat.matrix[2][0] = angle.sin();
            mat.matrix[2][2] = angle.cos();

            mat
        }
        pub fn rotate_z(matrix: Mat4, angle: f32) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][0] = angle.cos();
            mat.matrix[1][0] = angle.sin();

            mat.matrix[0][1] = -angle.sin();
            mat.matrix[1][1] = angle.cos();

            mat
        }

        pub fn apply_to_vec3(&self, vec: &Vec3) {}
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;

        #[test]
        fn matrix_initialization() {
            let mat_1 = Mat4::new();
            let mat_2 = Mat4::identity();

            assert_eq!(
                mat_1,
                Mat4 {
                    matrix: [[0.0; 4]; 4]
                }
            );
            assert_eq!(
                mat_2,
                Mat4 {
                    matrix: [
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0]
                    ]
                }
            );
        }

        #[test]
        fn matrix_translation() {}
    }
}
