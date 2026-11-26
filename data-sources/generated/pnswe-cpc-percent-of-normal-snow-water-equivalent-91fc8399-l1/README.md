# PNSWE cpc — Percent of Normal Snow Water Equivalent

WorldWideView Rust data-source package for `arcgis.91fc83990b67.l1`.

ArcGIS FeatureServer layer 'Percent of Normal Snow Water Equivalent' from 'PNSWE_cpc'. Snow Telemetry (SNOTEL) data from the National Resources Conservation Service for the Western United States. This selection is showing the percent of normal snow water equivalent.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91fc83990b6747768c455657b0677aaf
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/PNSWE_cpc/FeatureServer
- Layer: `Percent of Normal Snow Water Equivalent` (`esriGeometryPoint`)
- Owner: `NWS.NCEP.CPC_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
