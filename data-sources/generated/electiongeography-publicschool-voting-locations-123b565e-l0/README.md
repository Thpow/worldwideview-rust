# Election Geography Public School — Voting Locations

WorldWideView Rust data-source package for `arcgis.123b565ee9e6.l0`.

ArcGIS FeatureServer layer 'Voting Locations' from 'ElectionGeography_PublicSchool'. Calgary School Board trusstee districts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=123b565ee9e64f128a0d73ac53fcd07e
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/ElectionGeography_PublicSchool/FeatureServer
- Layer: `Voting Locations` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
