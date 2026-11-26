# Ukraine Humanitarian Aid — Seaports

WorldWideView Rust data-source package for `arcgis.5415456a4103.l0`.

ArcGIS FeatureServer layer 'Seaports' from 'Ukraine Humanitarian Aid'. Counts of people reached by humanitarian aid by Oblast in Ukraine. Also includes IDP and major transportation points.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5415456a410340789e44157612417a80
- Service: https://services9.arcgis.com/NpwFUWAmNhyx31by/arcgis/rest/services/Ukraine_Humanitarian_Aid/FeatureServer
- Layer: `Seaports` (`esriGeometryPoint`)
- Owner: `bladds_demo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
