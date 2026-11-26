# NWCC Fire History: NWCCFireHistory

WorldWideView Rust data-source package for `arcgis.9bfdf4448da7.l0`.

ArcGIS FeatureServer layer 'NWCCFireHistory' from 'NWCC Fire History'. Large fire perimeters compiled and maintained by NWCC starting in 2000. Layer is time-enabled on Date Conversion field.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9bfdf4448da74561b16a45bf7ab75b49
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/NWCC_Fire_History/FeatureServer
- Layer: `NWCCFireHistory` (`esriGeometryPolygon`)
- Owner: `nwcc.gis_nifc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
