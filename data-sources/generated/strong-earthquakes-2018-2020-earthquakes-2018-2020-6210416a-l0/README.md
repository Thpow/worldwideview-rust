# Strong Earthquakes 2018 2020

WorldWideView Rust data-source package for `arcgis.6210416abb7c.l0`.

ArcGIS FeatureServer layer 'Earthquakes 2018-2020' from 'Strong_Earthquakes_2018_2020'. World earthquakes of magnitude 5.7 and greater, for 3 years (2018 to 2020).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6210416abb7c4104871db3d6ee47285e
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Strong_Earthquakes_2018_2020/FeatureServer
- Layer: `Earthquakes 2018-2020` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
