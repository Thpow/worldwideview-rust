# Airport Regulations — Certified Airport

WorldWideView Rust data-source package for `arcgis.69b1b71ba8e6.l0`.

ArcGIS FeatureServer layer 'Certified Airport' from 'AIRPORT_REGULATIONS'. Airports, helipads, and water aerodromes of British Columbia. Not verified or to be used for navigation purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69b1b71ba8e64dce9ad8adefabc8832d
- Service: https://services1.arcgis.com/TLdVcW1aE8FOKj1g/arcgis/rest/services/AIRPORT_REGULATIONS/FeatureServer
- Layer: `Certified Airport` (`esriGeometryPoint`)
- Owner: `keith.holmes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
