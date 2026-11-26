# SamsaraAVL Public — Samsara AVL

WorldWideView Rust data-source package for `arcgis.5ea9c0377b9e.l0`.

ArcGIS FeatureServer layer 'Samsara AVL' from 'SamsaraAVL_PUBLIC'. GIS Layer utilized FME to convert Samsara API to lat/long truck locations for snow. View layer used for display on public facing map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ea9c0377b9e4b518836db52f94ee94e
- Service: https://services1.arcgis.com/tIBLyYZX96jUntYm/arcgis/rest/services/SamsaraAVL_PUBLIC/FeatureServer
- Layer: `Samsara AVL` (`esriGeometryPoint`)
- Owner: `streets.automation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
