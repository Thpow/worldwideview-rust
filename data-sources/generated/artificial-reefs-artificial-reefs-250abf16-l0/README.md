# Artificial Reefs

WorldWideView Rust data-source package for `arcgis.250abf163fc1.l0`.

ArcGIS FeatureServer layer 'Artificial Reefs' from 'Artificial Reefs'. Artificial reefs are structures constructed or placed in the ocean for the purpose of enhancing fishery resources and commercial and recreational fishing opportunities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=250abf163fc144e0912656ea94fbf2a3
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/ArtificialReefs/FeatureServer
- Layer: `Artificial Reefs` (`esriGeometryPoint`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
