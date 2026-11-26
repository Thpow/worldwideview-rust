# Onshore Hurricane Tracks Buffer

WorldWideView Rust data-source package for `arcgis.5edcb22e6ec9.l21`.

ArcGIS FeatureServer layer 'IBTrACS.1900_2022_hurricanes_buffer' from 'Onshore_Hurricane_Tracks_Buffer'. Information on landfalling hurricanes from 1900 to 2022. This is an embedded component of the Storm Surge Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5edcb22e6ec94db9b60ed66f802db5ce
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/onshore_hurricanes_buffer/FeatureServer
- Layer: `IBTrACS.1900_2022_hurricanes_buffer` (`esriGeometryPolygon`)
- Owner: `ggray_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
