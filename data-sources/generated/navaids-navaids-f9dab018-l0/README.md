# Navaids (jweaver Aviation Charting)

WorldWideView Rust data-source package for `arcgis.f9dab0184819.l0`.

ArcGIS FeatureServer layer 'NAVAIDS' from 'NAVAIDS'. NAVAIDS Worldwide

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9dab01848194beab14ea1383fe84014
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/NAVAIDS/FeatureServer
- Layer: `NAVAIDS` (`esriGeometryPoint`)
- Owner: `jweaver_AviationCharting`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
