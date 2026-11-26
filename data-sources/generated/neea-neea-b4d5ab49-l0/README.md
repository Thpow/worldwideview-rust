# NEEA

WorldWideView Rust data-source package for `arcgis.b4d5ab497764.l0`.

ArcGIS FeatureServer layer 'NEEA' from 'NEEA'. This dataset represents the BPA customers that are memebers of the Northwest Energy Alliance.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4d5ab49776444b1989073f0d79eff2d
- Service: https://services3.arcgis.com/Iz3chmSt4P7oOoZy/arcgis/rest/services/NEEA/FeatureServer
- Layer: `NEEA` (`esriGeometryPolygon`)
- Owner: `BPA_Publish`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
