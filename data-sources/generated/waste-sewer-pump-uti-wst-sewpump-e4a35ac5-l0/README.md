# Waste Sewer Pump — UTI WST Sewpump

WorldWideView Rust data-source package for `arcgis.e4a35ac57472.l0`.

ArcGIS FeatureServer layer 'UTI_WST_SEWPUMP' from 'Waste Sewer Pump'. Shows the location of sewer pumps within the City of Gold Coast area. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4a35ac5747246abbbf2a5a7179ec59c
- Service: https://services.arcgis.com/3vStCH7NDoBOZ5zn/arcgis/rest/services/Waste_Sewer_Pump/FeatureServer
- Layer: `UTI_WST_SEWPUMP` (`esriGeometryPoint`)
- Owner: `opendata_goldcoast`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
