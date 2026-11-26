# Spumvecag Online — Substation

WorldWideView Rust data-source package for `arcgis.42a52df8fa51.l0`.

ArcGIS FeatureServer layer 'Substation' from 'SPUMVECAGOnline'. SPU MVEC - Electric Distribution System - Review the Addition of MVEC Facilities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42a52df8fa5140278de01c0116b41f13
- Service: https://services6.arcgis.com/pnCzlKUkDYqrMphw/arcgis/rest/services/SPUMVECAGOnline/FeatureServer
- Layer: `Substation` (`esriGeometryPoint`)
- Owner: `jberken`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
