# Permits In Damaged Areas

WorldWideView Rust data-source package for `arcgis.f371d6acaa7c.l0`.

ArcGIS FeatureServer layer 'PermitsInDamagedAreas' from 'PermitsInDamagedAreas'. Selection of permit applications highlighting areas damaged in severe weather.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f371d6acaa7c4c77b2cfce7c6ebc6d4b
- Service: https://services5.arcgis.com/o6ioDArHE4is3oSE/arcgis/rest/services/PermitsInDamagedAreas/FeatureServer
- Layer: `PermitsInDamagedAreas` (`esriGeometryPoint`)
- Owner: `quentin.walker@ky.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
