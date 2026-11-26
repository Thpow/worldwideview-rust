# Aboriginal Land Types in Canada — Aboriginal Lands

WorldWideView Rust data-source package for `arcgis.be58540e15a6.l0`.

ArcGIS FeatureServer layer 'Aboriginal Lands' from 'Aboriginal Land Types in Canada'. Aboriginal Lands in Canada data - they include Indian Reserves, Land Claim Settlement Lands and Indian Land.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be58540e15a643eb95b440d70285703d
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/AboriginalLand_Type/FeatureServer
- Layer: `Aboriginal Lands` (`esriGeometryPolygon`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
