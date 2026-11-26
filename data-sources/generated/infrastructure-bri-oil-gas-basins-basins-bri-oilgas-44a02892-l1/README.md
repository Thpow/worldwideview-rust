# Infrastructure BRI Oil Gas Basins — Basins BRI OilGas

WorldWideView Rust data-source package for `arcgis.44a02892a58f.l1`.

ArcGIS FeatureServer layer 'Basins_BRI_OilGas' from 'Infrastructure_BRI_Oil_Gas_Basins'. Geologic basins for oil and gas extraction in within countries involved in the Belt and Road Initiative (BRI).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44a02892a58f4c829a5c7b3a794463cd
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Infrastructure_BRI_Oil_Gas_Basins/FeatureServer
- Layer: `Basins_BRI_OilGas` (`esriGeometryPolygon`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
