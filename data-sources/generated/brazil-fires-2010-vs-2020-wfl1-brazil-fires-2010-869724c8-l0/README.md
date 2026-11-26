# Brazil Fires 2010

WorldWideView Rust data-source package for `arcgis.869724c89881.l0`.

ArcGIS FeatureServer layer 'Brazil_Fires_2010' from 'Brazil Fires 2010 vs 2020_WFL1'. This map contains two layers, showing the instances of fire outbreaks in 2010 and 2020 respectively. The data is from the Global Fire Atlas. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=869724c898814e609dac9804ffd52beb
- Service: https://services.arcgis.com/ycIuRaoIC4UuCDAS/arcgis/rest/services/Brazil_Fires_2010_vs_2020_WFL1/FeatureServer
- Layer: `Brazil_Fires_2010` (`esriGeometryPolygon`)
- Owner: `ulrichs_UNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
