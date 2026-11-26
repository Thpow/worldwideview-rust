# PFA_Bathymetry: PFA_Bathymetry

WorldWideView Rust data-source package for `arcgis.a9023cc3bcfa.l0`.

ArcGIS FeatureServer layer 'PFA_Bathymetry' from 'PFA_Bathymetry'. This is bathymetry depth data for several state Public Fishing Areas in Georgia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9023cc3bcfa4c589bb16660e363ec5d
- Service: https://services6.arcgis.com/9QlSLDqa0P1cHLhu/arcgis/rest/services/PFA_Bathymetry/FeatureServer
- Layer: `PFA_Bathymetry` (`esriGeometryPolyline`)
- Owner: `dylan.severens_GADNRWRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
