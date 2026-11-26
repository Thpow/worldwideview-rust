# Aviation Infrastructure — Airports 2017 Commercial

WorldWideView Rust data-source package for `arcgis.e127ea460497.l0`.

ArcGIS FeatureServer layer 'Airports_2017_Commercial' from 'Aviation Infrastructure'. This layer depicts the location of Florida's Aviation Infrastructure including airports and spaceports.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e127ea4604974e3a8998b147c3b29ea5
- Service: https://services1.arcgis.com/O1JpcwDW8sjYuddV/arcgis/rest/services/Aviation/FeatureServer
- Layer: `Airports_2017_Commercial` (`esriGeometryPoint`)
- Owner: `levi.hannon_fdot9`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
