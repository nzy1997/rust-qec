"""Run the pinned BB144 Bravyi driver with a fixed shot count and seed."""

import argparse
import ast
import os
from pathlib import Path

import numpy as np


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('upstream', type=Path, help='Bravyi checkout with prepared TMP data')
    parser.add_argument('output', type=Path, help='new directory for this shard')
    parser.add_argument('trials', type=int)
    parser.add_argument('seed', type=int)
    args = parser.parse_args()
    if args.trials <= 0 or not 0 <= args.seed < 2**32:
        parser.error('expected a positive trial count and an unsigned 32-bit seed')

    upstream = args.upstream.resolve()
    source_path = upstream / 'decoder_run.py'
    source = ast.parse(source_path.read_bytes(), filename=str(source_path))
    trial_assignments = [
        node for node in source.body
        if isinstance(node, ast.Assign)
        and any(isinstance(target, ast.Name) and target.id == 'num_trials'
                for target in node.targets)
    ]
    if len(trial_assignments) != 1 or ast.literal_eval(trial_assignments[0].value) != 50_000:
        raise ValueError('expected the pinned upstream default of 50,000 trials')
    assignment = trial_assignments[0]
    assignment.value = ast.copy_location(ast.Constant(args.trials), assignment.value)
    code = compile(source, str(source_path), 'exec')

    model_path = upstream / 'TMP' / 'mydata_144_12_p_0.003_cycles_12'
    if not model_path.is_file():
        parser.error(f'run decoder_setup.py first to create {model_path}')
    args.output.mkdir(parents=True)
    os.chdir(args.output)
    Path('TMP').symlink_to(model_path.parent, target_is_directory=True)
    Path('CODE_144_12_12').mkdir()
    np.random.seed(args.seed)
    exec(code, {'__name__': '__main__', '__file__': str(source_path)})


if __name__ == '__main__':
    main()
