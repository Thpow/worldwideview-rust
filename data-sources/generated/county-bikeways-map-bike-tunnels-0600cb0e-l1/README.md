# County Bikeways Map — Bike Tunnels

WorldWideView Rust data-source package for `arcgis.0600cb0e8cfd.l1`.

ArcGIS FeatureServer layer 'Bike Tunnels' from 'County Bikeways Map'. Bike paths and associated data for the County Bikeways interactive map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0600cb0e8cfd422e8efbc6f52c62667d
- Service: https://services3.arcgis.com/HESxeTbDliKKvec2/arcgis/rest/services/County_Bikeways_Map/FeatureServer
- Layer: `Bike Tunnels` (`esriGeometryPoint`)
- Owner: `bmadden_lakecountyil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
