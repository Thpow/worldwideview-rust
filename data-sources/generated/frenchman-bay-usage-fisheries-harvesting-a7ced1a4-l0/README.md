# Frenchman Bay Usage — Fisheries harvesting

WorldWideView Rust data-source package for `arcgis.a7ced1a41ff3.l0`.

ArcGIS FeatureServer layer 'Fisheries harvesting' from 'Frenchman_Bay_Usage'. Crowdsourced data collected from attendees of Frenchman Bay Partners meetings on usage and concerns in Frenchman Bay, including current and future fisheries harvesting areas, marine research sites, pollution concerns, conservation areas, and DMR sites. Data collected by Chris Petersen, map produced by Truth Muller.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7ced1a41ff34820bdefb00004c0d167
- Service: https://services1.arcgis.com/0EOqWPtpCmgQr2ay/arcgis/rest/services/Frenchman_Bay_Usage/FeatureServer
- Layer: `Fisheries harvesting` (`esriGeometryPoint`)
- Owner: `coagis_org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
