# Connecticut Airports FAA

WorldWideView Rust data-source package for `arcgis.6110e8e90a10.l0`.

ArcGIS FeatureServer layer 'Airports FAA' from 'Connecticut Airports FAA'. Point features of airports in Connecticut, based on Federal Aviation Administration records.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6110e8e90a1047f3b2684dc0aa3756ca
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/AIRPORT_FAA/FeatureServer
- Layer: `Airports FAA` (`esriGeometryPoint`)
- Owner: `deepgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
