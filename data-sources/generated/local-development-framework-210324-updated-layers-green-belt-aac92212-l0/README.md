# Local Development Framework 210324 Updated Layers — Green Belt

WorldWideView Rust data-source package for `arcgis.aac9221299c2.l0`.

ArcGIS FeatureServer layer 'Green Belt' from 'Local Development Framework 210324 Updated Layers'. Updated Green Belt and Employment Allocation layers to be added to the Local Development Framework Application, as requested by Claire Millner on the 21/03/24

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aac9221299c2409cb04e314d40ae4075
- Service: https://services3.arcgis.com/HFpQvhZ7zqF7O2S8/arcgis/rest/services/Local_Development_Framework_210324_Updated_Layers/FeatureServer
- Layer: `Green Belt` (`esriGeometryPolygon`)
- Owner: `oscar.fitzpatrick_mcr_council`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
