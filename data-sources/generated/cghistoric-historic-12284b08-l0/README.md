# CGHistoric

WorldWideView Rust data-source package for `arcgis.12284b08da33.l0`.

ArcGIS FeatureServer layer 'Historic' from 'CGHistoric'. Parcels containing historic building in Coral Gables

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12284b08da334bd9aafdc7bed98aced7
- Service: https://services1.arcgis.com/ug7Y0GY6kYE0tf0p/arcgis/rest/services/CGHistoric/FeatureServer
- Layer: `Historic` (`esriGeometryPolygon`)
- Owner: `CGIT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
