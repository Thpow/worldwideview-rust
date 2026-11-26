# USCG Buoy Locations

WorldWideView Rust data-source package for `arcgis.b710475db2c5.l0`.

ArcGIS FeatureServer layer 'buoy_locations' from 'USCG Buoy Locations'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b710475db2c54ea38f2b523dc4453812
- Service: https://services.arcgis.com/bkrWlSKcjUDFDtgw/arcgis/rest/services/buoy_locations/FeatureServer
- Layer: `buoy_locations` (`esriGeometryPoint`)
- Owner: `aturner`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
