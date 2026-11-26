# Miss Tornado2020

WorldWideView Rust data-source package for `arcgis.3286dd172a78.l0`.

ArcGIS FeatureServer layer 'MissTornado2020' from 'Mississippi Tornado Events from 2000 to 2020_WFL1'. The tornado events in the state of Mississippi from the year 2000 until 2020. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3286dd172a7843a1bffd183c002bbde2
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Mississippi_Tornado_Events_from_2000_to_2020_WFL1/FeatureServer
- Layer: `MissTornado2020` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
