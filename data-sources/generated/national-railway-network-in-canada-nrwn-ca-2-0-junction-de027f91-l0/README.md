# National Railway Network in Canada — NRWN CA 2 0 Junction

WorldWideView Rust data-source package for `arcgis.de027f9157ab.l0`.

ArcGIS FeatureServer layer 'NRWN_CA_2_0_JUNCTION' from 'National Railway Network in Canada'. National Railway Network feature service which includes tracks, structures, junctions, crossings, marker posts, and stations. Le produit RFN comprend les classes : segment de voie ferroviaire, croisement ferroviaire, gare, panneau de point milliaire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de027f9157ab43e286dd7852f74ab2e8
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Canada_National_Railway_System_FEB2020/FeatureServer
- Layer: `NRWN_CA_2_0_JUNCTION` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
