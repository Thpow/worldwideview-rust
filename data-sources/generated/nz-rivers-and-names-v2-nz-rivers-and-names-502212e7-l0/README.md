# NZ Rivers and Names ( )

WorldWideView Rust data-source package for `arcgis.502212e71bce.l0`.

ArcGIS FeatureServer layer 'NZ Rivers and Names' from 'NZ Rivers and Names (v2)'. This layer can be used for New Zealand river catchment overlays with other data such as landcover, geology, land use rainfall etc. Each polygon has a catchment name that is associated with the major river that is contained within each polygon. All these catchment polygons are sea-draining (parent) large catchments.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=502212e71bce4c029de8a82cd5bc6302
- Service: https://services3.arcgis.com/fp1tibNcN9mbExhG/arcgis/rest/services/NZ_Rivers_and_Names_WFL1/FeatureServer
- Layer: `NZ Rivers and Names` (`esriGeometryPolyline`)
- Owner: `NIWA_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
