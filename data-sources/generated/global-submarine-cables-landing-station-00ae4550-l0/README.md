# Global Submarine Cables — Landing Station

WorldWideView Rust data-source package for `arcgis.00ae4550cd9b.l0`.

ArcGIS FeatureServer layer 'Landing Station' from 'Global Submarine Cables'. Global Submarine Cables and Landing Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00ae4550cd9b41dd93d33972bb8520bb
- Service: https://services.arcgis.com/bDAhvQYMG4WL8O5o/arcgis/rest/services/Global_Submarine_Cable_Map/FeatureServer
- Layer: `Landing Station` (`esriGeometryPoint`)
- Owner: `kvangraafeiland_oceans`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
