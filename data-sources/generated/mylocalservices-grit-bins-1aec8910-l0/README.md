# My Local Services — Grit Bins

WorldWideView Rust data-source package for `arcgis.1aec89109698.l0`.

ArcGIS FeatureServer layer 'Grit Bins' from 'MyLocalServices'. This feature layer contains information used for residents in the My Local Services App

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1aec891096984676a39f297caf75f384
- Service: https://services3.arcgis.com/1OATu14QvcQ3lnMw/arcgis/rest/services/MyLocalServices/FeatureServer
- Layer: `Grit Bins` (`esriGeometryPoint`)
- Owner: `ModernDesktop`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
