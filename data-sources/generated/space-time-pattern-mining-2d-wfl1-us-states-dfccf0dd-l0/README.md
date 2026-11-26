# Space Time Pattern Mining 2D — US States

WorldWideView Rust data-source package for `arcgis.dfccf0ddd7ae.l0`.

ArcGIS FeatureServer layer 'US_States' from 'Space_Time Pattern Mining 2D_WFL1'. Space-time analysis of Supplemental Nutrition Assistance Program (SNAP) participation rates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfccf0ddd7ae41f4af1306e1c447d8e8
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Space_Time_Pattern_Mining_2D_WFL1/FeatureServer
- Layer: `US_States` (`esriGeometryPolygon`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
