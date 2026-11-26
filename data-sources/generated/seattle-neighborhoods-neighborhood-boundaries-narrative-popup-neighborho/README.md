# Seattle Neighborhoods - Neighborhood Boundaries Narrative Popup — neighborhood map layers

WorldWideView Rust data-source package for `arcgis.3d8f1eacfa1b.l0`.

ArcGIS FeatureServer layer 'neighborhood_map_layers' from 'Seattle Neighborhoods - Neighborhood Boundaries Narrative Popup'. This layer shows City of Seattle neighborhood boundaries and includes a detailed popup of American Community Survey (ACS) 5-year series data of frequently requested topics. Data is pulled from block group tables for the most recent ACS vintage and summarized to the neighborhoods based on block group assignment. Seattle neighborhood geography of Cou

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d8f1eacfa1b40528d268953febbce6d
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
