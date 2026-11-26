# ATES Avalanche Classification

WorldWideView Rust data-source package for `arcgis.a4421349e561.l0`.

ArcGIS FeatureServer layer 'ATES Avalanche Classification' from 'ATES Avalanche Classification'. ATES is the avalanche terrain exposures scale. It is independent of stability. The terrain class remains the same no matter what the snow stability is. ATES was developed in Canada by Parks Canada and the Canadian Avalanche Association. It is designed to give users information on the level of exposure to avalanche hazard when they go into uncontrol

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4421349e56148a183aa7a501d2ca8c7
- Service: https://services1.arcgis.com/3JjYDyG3oajxU6HO/arcgis/rest/services/ATES_Avalanche_Classification/FeatureServer
- Layer: `ATES Avalanche Classification` (`esriGeometryPolygon`)
- Owner: `DOC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
