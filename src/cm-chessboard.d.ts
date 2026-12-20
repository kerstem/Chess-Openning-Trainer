declare module 'cm-chessboard' {
    export const COLOR: { white: string; black: string };
    export const FEN: { start: string; empty: string };

    export interface ChessboardOptions {
        position?: string;
        orientation?: string;
        assetsUrl?: string;
        assetsCache?: boolean;
        responsive?: boolean;
        style?: {
            cssClass?: string;
            showCoordinates?: boolean;
            borderType?: string;
            pieces?: { type?: string; file?: string; tileSize?: number };
            animationDuration?: number;
        };
        extensions?: any[];
    }

    export class Chessboard {
        constructor(element: HTMLElement, options?: ChessboardOptions);
        setPosition(fen: string, animated?: boolean): Promise<void>;
        getPosition(): string;
        setOrientation(color: string, animated?: boolean): Promise<void>;
        getOrientation(): string;
        getPiece(square: string): string | undefined;
        movePiece(from: string, to: string, animated?: boolean): Promise<void>;
        enableMoveInput(eventHandler: (event: any) => boolean, color?: string): void;
        disableMoveInput(): void;
        destroy(): void;
    }
}