# Seattle Neighborhoods - Top 50 American Community Survey Data — neighborhood map layers

WorldWideView Rust data-source package for `arcgis.67cfe2dd8f0b.l0`.

ArcGIS FeatureServer layer 'neighborhood_map_layers' from 'Seattle Neighborhoods - Top 50 American Community Survey Data'. City of Seattle neighborhood boundaries with American Community Survey (ACS) 5-year series data of frequently requested topics. Data is pulled from block group tables for the most recent ACS vintage and summarized to the neighborhoods based on block group assignment. Seattle neighborhood geography of Council Districts, Comprehensive Plan Growth Are

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67cfe2dd8f0b475891b8feba89037303
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/neighborhood_map_layers/FeatureServer
- Layer: `neighborhood_map_layers` (`esriGeometryPolygon`)
- Owner: `Planning_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
