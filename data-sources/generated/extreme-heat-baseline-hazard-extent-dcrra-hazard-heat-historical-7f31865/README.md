# hazard heat historical

WorldWideView Rust data-source package for `arcgis.7f318651c030.l147`.

ArcGIS FeatureServer layer 'hazard_heat_historical' from 'Extreme Heat (Baseline) - Hazard Extent  - DCRRA'. Areas where the frequency of the 3-day average daily mean temperature exceeds the 50-year event over the historical period (1971-2000).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f318651c03046c79ed58c61b9df4886
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/latest_hazard_heat_historical/FeatureServer
- Layer: `hazard_heat_historical` (`esriGeometryPolygon`)
- Owner: `PX.DCRRA.Edit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
