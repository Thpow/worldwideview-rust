# Rustic Roads: Rustic Roads

WorldWideView Rust data-source package for `arcgis.f072dae81ef2.l1`.

ArcGIS FeatureServer layer 'Rustic Roads' from 'Rustic Roads'. Rustic Roads are historic and scenic roadways that reflect the agricultural character and rural origins of the County. Preservation of rustic roads must be achieved by retaining certain physical features of rustic roads and by certain right-of-way maintenance procedures.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f072dae81ef24c329e38223aad9cdb23
- Service: https://montgomeryplans.org/server/rest/services/Overlays/Rustic_Roads/FeatureServer
- Layer: `Rustic Roads` (`esriGeometryPolyline`)
- Owner: `cgmcgove`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
