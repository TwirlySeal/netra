use clap::{Parser, Subcommand};
use ipnet::IpNet;
use std::net::{Ipv4Addr, Ipv6Addr};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    // Aggregate multiple IP addresses
    Supernet {
        networks: Vec<IpNet>,
    },

    // Subnet an IP address with a new prefix
    Subnet {
        network: IpNet,

        #[arg(value_parser = clap::value_parser!(u8).range(0..=30))]
        new_prefix: u8,
    },

    // Display info for an IP network address
    Info {
        network: IpNet,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Supernet { networks } => {
            let supernetted = IpNet::aggregate(networks);
            for net in supernetted {
                display(&net);
                println!();
            }
        }

        Commands::Subnet {
            network,
            new_prefix,
        } => {
            let subnets = network.subnets(*new_prefix).unwrap();
            for net in subnets {
                display(&net);
                println!();
            }
        }

        Commands::Info { network } => {
            display(&network);
        }
    }
}

fn display(ip: &IpNet) {
    match ip {
        IpNet::V4(net) => {
            let network_addr = net.network();
            let net_addr_u32 = u32::from(network_addr);

            let broadcast = net.broadcast();
            let broadcast_u32 = u32::from(broadcast);

            let prefix_len = net.prefix_len();

            // Handle /31 and /32 edge cases
            let (usable_count, first_host, last_host) = if prefix_len == 32 {
                (1, network_addr, network_addr)
            } else if prefix_len == 31 {
                (2, network_addr, broadcast)
            } else {
                let total = 2u32.pow(32 - net.prefix_len() as u32);
                let usable = total.saturating_sub(2);

                let first = Ipv4Addr::from(net_addr_u32.saturating_add(1));
                let last = Ipv4Addr::from(broadcast_u32.saturating_sub(1));
                (usable, first, last)
            };

            println!("Network address: {}", network_addr);
            println!("Subnet mask: {}", net.netmask());
            println!("Usable addresses: {}", usable_count);
            println!("First host address: {}", first_host);
            println!("Last host address: {}", last_host);
        },

        IpNet::V6(net) => {
            let network_addr = net.network();
            println!("Network address: {}", network_addr);

            let prefix_len = net.prefix_len();
            println!("Prefix length: /{}", prefix_len);

            print!("Assignable addresses: ");
            if prefix_len == 0 {
                // Print 2^128 without bigint or hardcoding
                let base: f64 = 2.0;
                let power: f64 = 128.0;

                let log_total = power * base.log10();

                let exponent = log_total.floor();
                let fraction = log_total - exponent;

                let coefficient = 10.0_f64.powf(fraction);

                println!("{:.2}e{}", coefficient, exponent);
            } else {
                println!("{:.2e}", 1u128 << (128 - net.prefix_len()));
            }

            // For /128, first is the network address itself
            let first_assignable = if prefix_len == 128 {
                network_addr
            } else {
                Ipv6Addr::from(u128::from(network_addr).saturating_add(1))
            };
            println!("First assignable address: {}", first_assignable);

            // Since there is no such thing as a broadcast address for IPv6, this returns the last address.
            println!("Last assignable address: {}", net.broadcast());
        },
    }
}
