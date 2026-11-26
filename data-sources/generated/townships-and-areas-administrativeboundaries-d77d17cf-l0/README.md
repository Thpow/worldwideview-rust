# Townships and Areas — Administrative Boundaries

WorldWideView Rust data-source package for `arcgis.d77d17cf3ec2.l0`.

ArcGIS FeatureServer layer 'AdministrativeBoundaries' from 'Townships and Areas'. A series of township and area boundaries that form a continuous index to the province of Ontario.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d77d17cf3ec24c1dbab2ac2f6bbb881d
- Service: https://services2.arcgis.com/zVN3OC2fz0Sgv7ip/arcgis/rest/services/Townships_and_Areas/FeatureServer
- Layer: `AdministrativeBoundaries` (`esriGeometryPolygon`)
- Owner: `dorlandge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
