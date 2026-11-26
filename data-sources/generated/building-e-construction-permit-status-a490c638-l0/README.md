# Building E Construction — Permit Status

WorldWideView Rust data-source package for `arcgis.a490c638cbaf.l0`.

ArcGIS FeatureServer layer 'Permit Status' from 'Building_E_Construction'. Building E construction data. gathered from the Esri AEC team.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a490c638cbaf4029aad01cd3e22f425d
- Service: https://services6.arcgis.com/BOyjo7Mr9GJrhrDr/arcgis/rest/services/Building_E_Construction/FeatureServer
- Layer: `Permit Status` (`esriGeometryPoint`)
- Owner: `vanderson_NGF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
