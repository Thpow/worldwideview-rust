# Sewer Service Area (Rochester NHGIS)

WorldWideView Rust data-source package for `arcgis.d714fd0c54b2.l0`.

ArcGIS FeatureServer layer 'SewerServiceArea' from 'SewerServiceArea'. Sewer Service Area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d714fd0c54b24a8c8907e222c48bc47c
- Service: https://services.arcgis.com/tslDSeWNuCpGNCV9/arcgis/rest/services/SewerServiceArea/FeatureServer
- Layer: `SewerServiceArea` (`esriGeometryPolygon`)
- Owner: `RochesterNHGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
