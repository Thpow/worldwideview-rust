# Department of Conservation Marine Reserves — DOC Marine Reserves

WorldWideView Rust data-source package for `arcgis.1a603ffb236f.l0`.

ArcGIS FeatureServer layer 'DOC Marine Reserves' from 'Department of Conservation Marine Reserves'. This map shows an overview of the marine reserves in New Zealand. Marine Reserves are administered by the Department of Conservation. Definitions of the boundaries of Marine Reserves are contained within the various fisheries regulations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a603ffb236f47f483d88bd8d2ef382f
- Service: https://services1.arcgis.com/3JjYDyG3oajxU6HO/ArcGIS/rest/services/DOC_Marine_Reserves/FeatureServer
- Layer: `DOC Marine Reserves` (`esriGeometryPolygon`)
- Owner: `MPIGeospatialManagement`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
