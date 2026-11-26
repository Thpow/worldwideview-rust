# Underground Utilities — Sewer Structures

WorldWideView Rust data-source package for `arcgis.bccf8a3426e9.l0`.

ArcGIS FeatureServer layer 'Sewer Structures' from 'UndergroundUtilities'. Hosted feature service of the LACSD underground utilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bccf8a3426e94a1dbd2c4ac5ab523b8e
- Service: https://services6.arcgis.com/mfr5GsRh8UYwsJgO/arcgis/rest/services/UndergroundUtilities/FeatureServer
- Layer: `Sewer Structures` (`esriGeometryPoint`)
- Owner: `nathanheick@lacsd.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
