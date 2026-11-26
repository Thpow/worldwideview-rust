# Katy ISD Land Use Zones — KISD LUZ

WorldWideView Rust data-source package for `arcgis.4b7e7810f97d.l0`.

ArcGIS FeatureServer layer 'KISD_LUZ' from 'Katy ISD Land Use Zones'. Katy ISD land use zones used to define school attendance boundaries and support district planning. The service includes zone attributes and acreage information for managing annual boundary updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b7e7810f97d417cac81811e34cc6806
- Service: https://services2.arcgis.com/9CHraavTCffxXvGX/arcgis/rest/services/KISD_LUZ/FeatureServer
- Layer: `KISD_LUZ` (`esriGeometryPolygon`)
- Owner: `G2061343@katyisd.org_katyisd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
