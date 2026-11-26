# Legger Watersysteem — Afsluitmiddel

WorldWideView Rust data-source package for `arcgis.9ed81eb37a2f.l2`.

ArcGIS FeatureServer layer 'Afsluitmiddel' from 'Legger Watersysteem'. De legger geeft aan waar de wateren zich bevinden, wat de categorie van de wateren zijn en waar de zones liggen waarvoor de verboden en geboden uit de Keur van Waterschap Vallei en Veluwe gelden.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ed81eb37a2f4e27a98fa85d43e27cb7
- Service: https://services1.arcgis.com/ug8NBKcLHVNmdmdt/arcgis/rest/services/Legger_Watersysteem/FeatureServer
- Layer: `Afsluitmiddel` (`esriGeometryPoint`)
- Owner: `ValleienVeluwe`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
