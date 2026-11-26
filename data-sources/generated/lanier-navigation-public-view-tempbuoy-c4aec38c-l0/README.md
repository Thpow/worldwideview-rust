# Lanier Navigation Public View — TempBuoy

WorldWideView Rust data-source package for `arcgis.c4aec38cb839.l0`.

ArcGIS FeatureServer layer 'TempBuoy' from 'Lanier Navigation Public View'. USACE inventory of navigation buoys, regulatory markers, low water buoys, and restricted surface areas on Lake Lanier, GA. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4aec38cb8394e55b22605f8ab1bc653
- Service: https://services2.arcgis.com/sdTb0lsRURdKFejG/arcgis/rest/services/Lanier_Navigation_Public_View/FeatureServer
- Layer: `TempBuoy` (`esriGeometryPoint`)
- Owner: `zlinfante_cesamusace`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
