# Point layer

WorldWideView Rust data-source package for `arcgis.0b0ff125207a.l0`.

ArcGIS FeatureServer layer 'Point layer' from '20211003_SSI_Zone2_TeamC_Ian_Images'. Post Hurricane Ian ground level imagery of damaged structures taken on October 3rd, 2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b0ff125207a4bddbcc060de719bbfee
- Service: https://services7.arcgis.com/OnCt8XFWOgmkvMJE/arcgis/rest/services/20211003_SSI_Zone2_TeamC_Ian_Images/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `SanibelGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
