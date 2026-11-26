# PWS All Sources 2021 Public — All PWS Sources2021 No DoD

WorldWideView Rust data-source package for `arcgis.26cafad93a94.l0`.

ArcGIS FeatureServer layer 'AllPWSSources2021_No_DoD' from 'PWS All Sources 2021 Public'. All PWS Sources (Surface Water and Groundwater) from January 2021 for use in public maps and apps. Sources on military bases and DoD have been removed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=26cafad93a94420fb74fdc7f04b922a8
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/PWS_All_Sources_2021_Public/FeatureServer
- Layer: `AllPWSSources2021_No_DoD` (`esriGeometryPoint`)
- Owner: `apterbeek1_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
