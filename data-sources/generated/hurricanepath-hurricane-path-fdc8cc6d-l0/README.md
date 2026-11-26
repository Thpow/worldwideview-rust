# Hurricane Path

WorldWideView Rust data-source package for `arcgis.fdc8cc6d10db.l0`.

ArcGIS FeatureServer layer 'Hurricane Path' from 'HurricanePath'. Paths of the hurricanes that impacted the Kissimmee Utility Authority in the summer of 2004.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fdc8cc6d10db4549a8bcc5d61f51858b
- Service: https://services2.arcgis.com/fwC5h1qdAfuCSfet/arcgis/rest/services/HurricanePath/FeatureServer
- Layer: `Hurricane Path` (`esriGeometryPolyline`)
- Owner: `KUAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
