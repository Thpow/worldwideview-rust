# Public Basic FEC System — Pole

WorldWideView Rust data-source package for `arcgis.e75c65f850d0.l7`.

ArcGIS FeatureServer layer 'Pole' from 'Public_Basic_FEC_System'. Publicly available electrical grid information provided by Flathead Electric Cooperative in Kalispell Montana.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e75c65f850d04ae38db3b324c0b4e60a
- Service: https://services2.arcgis.com/B3FuYHZpRXI3e6dB/arcgis/rest/services/Public_Basic_FEC_System/FeatureServer
- Layer: `Pole` (`esriGeometryPoint`)
- Owner: `clnovotny`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
