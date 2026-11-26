# Ship Positions — Ship Position

WorldWideView Rust data-source package for `arcgis.1d75b9af0edf.l0`.

ArcGIS FeatureServer layer 'Ship Position' from 'ShipPositions'. Vessel tracks reported through Ship's Automatic Identification System (AIS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d75b9af0edf4e969ccc67a325187849
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/ShipPositions/FeatureServer
- Layer: `Ship Position` (`esriGeometryPoint`)
- Owner: `johnfry10`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
