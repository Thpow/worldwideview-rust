# flood 2021 2024 stormdat

WorldWideView Rust data-source package for `arcgis.05a40bd21255.l0`.

ArcGIS FeatureServer layer 'flood_2021_2024_stormdat' from 'flood_2021_2024_stormdat'. The layer contains polygons of flood events (urban flood, river flood, and flash flood) from 2021-2024 for Puerto Rico and the Virgin Islands. The data was obtained directly from NOAA's Storm Data database. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05a40bd212554182bab815748b1a1bdf
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/flood_2021_2024_stormdat/FeatureServer
- Layer: `flood_2021_2024_stormdat` (`esriGeometryPolygon`)
- Owner: `NWS.SJU_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
