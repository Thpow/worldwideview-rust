# Data Center Locations with Building Permits on Record — data center permits last five years

WorldWideView Rust data-source package for `arcgis.783509c97e8c.l0`.

ArcGIS FeatureServer layer 'data_center_permits_last_five_years_points' from 'Data Center Locations with Building Permits on Record'. Where data centers are being built. 2,772 US data center locations holding 14,863 construction permits, sourced directly from permit jurisdictions by Shovels.ai, using the same definition as the Shovels datacenters map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=783509c97e8c484884f3def914125955
- Service: https://services5.arcgis.com/ygiShlCiglrHaijs/arcgis/rest/services/data_center_permits_last_five_years/FeatureServer
- Layer: `data_center_permits_last_five_years_points` (`esriGeometryPoint`)
- Owner: `ianwellskennedy_shovels`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
