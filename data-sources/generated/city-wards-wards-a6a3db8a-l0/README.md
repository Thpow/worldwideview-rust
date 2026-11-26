# City Wards (Rochester NHGIS)

WorldWideView Rust data-source package for `arcgis.a6a3db8a34b5.l0`.

ArcGIS FeatureServer layer 'Wards' from 'City Wards'. City Ward Boundaries

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a6a3db8a34b5487c97c2165362b3d605
- Service: https://services.arcgis.com/tslDSeWNuCpGNCV9/arcgis/rest/services/WardsBasic/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `RochesterNHGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
