use clap::{Parser, Subcommand};
use ipnet::Ipv4Net;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    // Aggregate multiple IP addresses
    Supernet {
        networks: Vec<Ipv4Net>,
    },

    // Subnet an IP address with a new prefix
    Subnet {
        network: Ipv4Net,

        #[arg(value_parser = clap::value_parser!(u8).range(0..=30))]
        new_prefix: u8,
    },

    // Display info for an IP network address
    Info {
        network: Ipv4Net,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Supernet { networks } => {
            let supernetted = Ipv4Net::aggregate(networks);
            for net in supernetted {
                display(&net);
                println!()
            }
        }

        Commands::Subnet {
            network,
            new_prefix,
        } => {
            let subnets = network.subnets(*new_prefix).unwrap();
            for net in subnets {
                display(&net);
                println!()
            }
        }

        Commands::Info { network } => {
            display(&network);
        }
    }
}

fn display(ip: &Ipv4Net) {
    let mut hosts = ip.hosts();
    let mut count = 1;
    let first = hosts.next().unwrap();

    let last = hosts
        .fold(None, |_, h| {
            count += 1;
            Some(h)
        })
        .unwrap();

    println!(
        "\
Network address: {}
Subnet mask: {}
Number of usable addresses: {}
First usable address: {}
Last usable address: {}
Broadcast address: {}\
",
        ip.network(),
        ip.netmask(),
        count,
        first,
        last,
        ip.broadcast()
    );
}
