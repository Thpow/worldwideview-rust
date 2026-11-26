# Buildings BlindSpots

WorldWideView Rust data-source package for `arcgis.2fa9bbb3ecf9.l77`.

ArcGIS FeatureServer layer 'Buildings_BlindSpots' from 'BlindSpots_WFL1'. Identify Blind Spots for chapter3A

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fa9bbb3ecf94bd5a75fafd6f4d631b4
- Service: https://services7.arcgis.com/kJjJ8lxiyn8LOYyS/arcgis/rest/services/BlindSpots_WFL1/FeatureServer
- Layer: `Buildings_BlindSpots` (`esriGeometryPoint`)
- Owner: `3036639912`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
