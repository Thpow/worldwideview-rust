# Whitehaven Reference Data — Whitehaven Biodiversity Gates Sep24

WorldWideView Rust data-source package for `arcgis.192524287407.l9`.

ArcGIS FeatureServer layer 'Whitehaven_Biodiversity_Gates_Sep24' from 'Whitehaven_Reference_Data'. Reference layers for Whitehaven projects. Includes biodiversity properties, fire trails and 1080 bait stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1925242874074dad830db1c4b4f2f0cf
- Service: https://services3.arcgis.com/g5gCMjL8hRn7DHCR/arcgis/rest/services/Whitehaven_Reference_Data/FeatureServer
- Layer: `Whitehaven_Biodiversity_Gates_Sep24` (`esriGeometryPoint`)
- Owner: `accounts@ecoplanning.com.au`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
