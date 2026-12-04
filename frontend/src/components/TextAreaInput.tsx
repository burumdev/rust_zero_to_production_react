import { useEffect, useRef } from 'react';

interface TextAreaInputProps {
  placeholder?: string;
  isFocused?: boolean;
  onChange: (e: any) => void;
  value: string;
  errorStr?: string;
  rows?: number;
  isResizable?: boolean;
}

const TextAreaInput: React.FC<TextAreaInputProps> = ({
  placeholder,
  isFocused,
  onChange,
  value,
  errorStr = '',
  rows = 2,
  isResizable = false,
}) => {
  const inputRef = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    if (isFocused && inputRef.current) {
      inputRef.current.focus();
    }
  }, [isFocused]);

  return (
    <div className="w-full h-full">
      <div className="textinput w-full h-full">
        <textarea
          ref={inputRef}
          className={`step-box px-3 py-2 placeholder-yellow-100 bg-yellow w-full h-full${!isResizable && ' resize-none'}`}
          placeholder={placeholder || undefined}
          onChange={(e) => onChange(e)}
          value={value}
          rows={rows}
        />
      </div>
      {errorStr !== '' && (
        <div className="mt-1 text-sm text-error">{errorStr}</div>
      )}
    </div>
  );
};

export default TextAreaInput;
