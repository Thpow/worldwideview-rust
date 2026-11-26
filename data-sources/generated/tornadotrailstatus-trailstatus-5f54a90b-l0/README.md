# Tornado Trail Status (sfrank TB)

WorldWideView Rust data-source package for `arcgis.5f54a90b9edb.l0`.

ArcGIS FeatureServer layer 'TrailStatus' from 'TornadoTrailStatus'. List of the trails in Northwest Arkansas (Bentonville, and Bella Vista) and the trail status after the May 2024 tornado and what is open for the public. This is to be used for the public and see what access they have to trails. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f54a90b9edb4e068b0e35690c7b3c53
- Service: https://services3.arcgis.com/Saiq4fph9UFbozPk/arcgis/rest/services/TornadoTrailStatus/FeatureServer
- Layer: `TrailStatus` (`esriGeometryPolyline`)
- Owner: `sfrank_TB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
