# Natural Disasters — Earthquakes

WorldWideView Rust data-source package for `arcgis.6d1726601034.l1`.

ArcGIS FeatureServer layer 'Earthquakes' from 'NaturalDisasters'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d172660103441e0946478512e144ced
- Service: https://services2.arcgis.com/No7KRrFgpO516cMP/arcgis/rest/services/NaturalDisasters/FeatureServer
- Layer: `Earthquakes` (`esriGeometryPoint`)
- Owner: `GTKWebGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
