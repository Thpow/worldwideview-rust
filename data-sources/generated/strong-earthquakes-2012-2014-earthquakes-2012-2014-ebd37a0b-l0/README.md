# Strong Earthquakes 2012 2014

WorldWideView Rust data-source package for `arcgis.ebd37a0bbab3.l0`.

ArcGIS FeatureServer layer 'Earthquakes 2012-2014' from 'Strong_Earthquakes_2012_2014'. World earthquakes of magnitude 5.7 and greater, for 3 years (2012 to 2014).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ebd37a0bbab34f878ed845209f649ce1
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Strong_Earthquakes_2012_2014/FeatureServer
- Layer: `Earthquakes 2012-2014` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
