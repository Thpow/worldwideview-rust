# Land Ports of Entry (PoE) (CBSA) / Points d'entrée terrestres (ASFC) — Air (CBSA)

WorldWideView Rust data-source package for `arcgis.badb91eab03b.l0`.

ArcGIS FeatureServer layer 'Air (CBSA)' from 'Land Ports of Entry (PoE) (CBSA) / Points d'entrée terrestres (ASFC)'. U.S. - Canada land Ports of Entry (POEs) / Points d'entrée terrestres.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=badb91eab03b4a88b65d7f34c1da6c79
- Service: https://services.arcgis.com/txWDfZ2LIgzmw5Ts/arcgis/rest/services/Point_of_Entry/FeatureServer
- Layer: `Air (CBSA)` (`esriGeometryPoint`)
- Owner: `cbouchar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
