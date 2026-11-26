# KentCo Substation Locations

WorldWideView Rust data-source package for `arcgis.143e671858ab.l0`.

ArcGIS FeatureServer layer 'KentCo_SubstationLocations' from 'KentCo_SubstationLocations'. Map showing electric substations in Kent County, Maryland, and surrounding area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=143e671858ab4335bec19c5c7e075184
- Service: https://services6.arcgis.com/RWHujKM5TItecIqp/arcgis/rest/services/KentCo_SubstationLocations/FeatureServer
- Layer: `KentCo_SubstationLocations` (`esriGeometryPoint`)
- Owner: `KentCountyMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
