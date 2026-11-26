# National Tunnel Inventory

WorldWideView Rust data-source package for `arcgis.77879ddb06eb.l0`.

ArcGIS FeatureServer layer 'National Tunnel Inventory' from 'National Tunnel Inventory'. Data in the NTI is used to meet legislative reporting requirements and provide tunnel owners, the Federal Highway Administration (FHWA) and the general public with information on the number and condition of the Nation’s tunnels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77879ddb06eb49d4a4a57298177bcd87
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Tunnel_Inventory/FeatureServer
- Layer: `National Tunnel Inventory` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
