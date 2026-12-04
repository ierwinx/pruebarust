export interface SharedProps {
    auth?: {
        user: { nombre: string; rol: string } | null;
        gestionar: boolean;
    };
    [key: string]: unknown;
}

export interface Alumno {
    id: number;
    matricula: string;
    nombre: string;
    apellidos: string;
    grado: number;
    grupo: string;
}

export interface AlumnoResumen extends Alumno {
    promedio: number | null;
    examenes: number;
    presentados: number;
}

export interface Calificacion {
    id: number;
    materia: string;
    periodo: number;
    presento_examen: boolean;
    fecha_examen: string | null;
    calificacion: number | string | null;
}
