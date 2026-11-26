# Addresses (York County, SC) — Addresses

WorldWideView Rust data-source package for `arcgis.d79817a71b4d.l0`.

ArcGIS FeatureServer layer 'Addresses' from 'Addresses (York County, SC)'. This address layer represents address points in York County, South Carolina. Addresses are updated daily by York County and City of Rock Hill staff, who maintain these data as the authoritative source for the jurisdiction.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d79817a71b4d4d70b22224828614ec3c
- Service: https://services1.arcgis.com/2AGLxyiJoNiVHKwq/arcgis/rest/services/Addresses/FeatureServer
- Layer: `Addresses` (`esriGeometryPoint`)
- Owner: `yorkcountysc_gisonline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
