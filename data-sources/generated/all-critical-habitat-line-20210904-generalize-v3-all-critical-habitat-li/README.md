# All critical habitat line generalized

WorldWideView Rust data-source package for `arcgis.07b012077241.l123`.

ArcGIS FeatureServer layer 'All_critical_habitat_line_generalized' from 'All_critical_habitat_line_20210904_generalize_v3'. The "All_critical_habitat_line_YYYYMMDD" feature class is the output from merging all available line data for proposed and designated critical habitat. The...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07b0120772414f7eaa7bf9afd9531dc2
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/All_critical_habitat_line_20210904_generalize_v3/FeatureServer
- Layer: `All_critical_habitat_line_generalized` (`esriGeometryPolyline`)
- Owner: `jonathan.molineaux_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
